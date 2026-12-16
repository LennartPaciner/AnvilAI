//! Bindet einen Prozess an die App: Endet sie, auch durch Absturz, beendet Windows ihn mit.
//! Der Job begrenzt ihn außerdem so, dass der PC während einer Generierung benutzbar bleibt.

use crate::error::{AppError, Result};
use std::os::windows::io::{AsHandle, AsRawHandle};
use std::process::Child;
use std::time::Duration;
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_SCHEDULINGPRIORITYCLASS_BELOW_NORMAL, D3DKMTSetProcessSchedulingPriorityClass,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_CPU_RATE_CONTROL_ENABLE,
    JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PRIORITY_CLASS, JOBOBJECT_CPU_RATE_CONTROL_INFORMATION,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECTINFOCLASS, JobObjectCpuRateControlInformation,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows::Win32::System::Threading::BELOW_NORMAL_PRIORITY_CLASS;

/// Höchster Anteil an der gesamten Prozessorleistung, auch bei selbst gewählten Threads.
const CPU_PERCENT: u32 = 75;

pub struct Job(HANDLE);

// SAFETY: Ein Job-Handle darf aus jedem Thread benutzt und geschlossen werden.
unsafe impl Send for Job {}

impl Job {
    /// `T` muss zur Art `class` gehören.
    unsafe fn set<T>(&self, class: JOBOBJECTINFOCLASS, info: &T) -> Result<()> {
        // SAFETY: `info` lebt während des Aufrufs, die Größe stammt aus seinem Typ.
        unsafe {
            SetInformationJobObject(
                self.0,
                class,
                (&raw const *info).cast(),
                size_of::<T>() as u32,
            )
        }
        .map_err(|e| AppError::new("engine_start", e))
    }

    pub fn attach(child: &Child) -> Result<Self> {
        let err = |e| AppError::new("engine_start", e);
        // SAFETY: Alle Handles und Zeiger sind für die Dauer der Aufrufe gültig.
        unsafe {
            let job = Job(CreateJobObjectW(None, None).map_err(err)?);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags =
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_PRIORITY_CLASS;
            // Andere Programme kommen zuerst dran. Die Engine kann das nicht selbst ändern.
            info.BasicLimitInformation.PriorityClass = BELOW_NORMAL_PRIORITY_CLASS.0;
            let mut cpu = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION {
                ControlFlags: JOB_OBJECT_CPU_RATE_CONTROL_ENABLE
                    | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP,
                ..Default::default()
            };
            cpu.Anonymous.CpuRate = CPU_PERCENT * 100;
            job.set(JobObjectExtendedLimitInformation, &info)?;
            job.set(JobObjectCpuRateControlInformation, &cpu)?;
            AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())).map_err(err)?;
            Ok(job)
        }
    }
}

/// Gibt Desktop und anderen Programmen auf der Grafikkarte Vorrang. Windows nimmt das erst
/// an, kurz nachdem der Prozess läuft, deshalb mehrere Versuche im Hintergrund. Klappt es
/// nie, läuft die Engine trotzdem.
pub fn lower_gpu_priority(child: &Child) {
    // Eigenes Handle: Es bleibt gültig, auch wenn der Prozess inzwischen endet.
    let Ok(process) = child.as_handle().try_clone_to_owned() else {
        return;
    };
    std::thread::spawn(move || {
        for _ in 0..50 {
            // SAFETY: Das Handle gehört diesem Thread.
            let status = unsafe {
                D3DKMTSetProcessSchedulingPriorityClass(
                    HANDLE(process.as_raw_handle()),
                    D3DKMT_SCHEDULINGPRIORITYCLASS_BELOW_NORMAL,
                )
            };
            if status.is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: Das Handle gehört uns und wird genau einmal geschlossen.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use windows::Win32::System::{
        JobObjects::QueryInformationJobObject, Threading::GetPriorityClass,
    };

    #[test]
    fn engine_cannot_take_the_whole_pc() {
        let mut child = Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let job = Job::attach(&child).unwrap();
        // SAFETY: Beide Handles leben bis zum Ende des Tests.
        let (priority, cpu) = unsafe {
            let mut cpu = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION::default();
            QueryInformationJobObject(
                Some(job.0),
                JobObjectCpuRateControlInformation,
                (&raw mut cpu).cast(),
                size_of_val(&cpu) as u32,
                None,
            )
            .unwrap();
            let process = HANDLE(child.as_raw_handle());
            (GetPriorityClass(process), cpu.Anonymous.CpuRate)
        };
        assert_eq!(priority, BELOW_NORMAL_PRIORITY_CLASS.0);
        assert_eq!(cpu, CPU_PERCENT * 100);
        drop(job);
        child.wait().unwrap();
    }

    #[test]
    fn closing_the_job_ends_the_process() {
        let mut child = Command::new("ping")
            .args(["-n", "30", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let job = Job::attach(&child).unwrap();
        assert!(child.try_wait().unwrap().is_none());
        drop(job);
        let start = std::time::Instant::now();
        child.wait().unwrap();
        assert!(start.elapsed().as_secs() < 5);
    }
}
