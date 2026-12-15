//! Bindet einen Prozess an die App: Endet sie, auch durch Absturz, beendet Windows ihn mit.

use crate::error::{AppError, Result};
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

pub struct Job(HANDLE);

// SAFETY: Ein Job-Handle darf aus jedem Thread benutzt und geschlossen werden.
unsafe impl Send for Job {}

impl Job {
    pub fn attach(child: &Child) -> Result<Self> {
        let err = |e| AppError::new("engine_start", e);
        // SAFETY: Alle Handles und Zeiger sind für die Dauer der Aufrufe gültig.
        unsafe {
            let job = Job(CreateJobObjectW(None, None).map_err(err)?);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const info).cast(),
                size_of_val(&info) as u32,
            )
            .map_err(err)?;
            AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())).map_err(err)?;
            Ok(job)
        }
    }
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
