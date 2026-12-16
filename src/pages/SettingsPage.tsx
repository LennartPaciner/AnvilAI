import { api } from "../api";
import { FirewallLock } from "../components/FirewallLock";
import { bytes } from "../format";
import { t } from "../i18n";
import { type Theme, useStore } from "../state";

const THEMES: Theme[] = ["system", "light", "dark"];

export function SettingsPage() {
  const store = useStore();
  const { info, engines, folders, hardware, theme, setTheme, run, ask, say } = store;

  const addEngine = async (adapter: string) => {
    const path = await api.pickFile(adapter, ["exe"]);
    if (!path) return;
    ask({
      title: t("settings.engineConfirm"),
      text: t("settings.engineConfirmText", { path }),
      action: t("settings.engineRun"),
      run: () => void run(() => api.addEngine(adapter, path)),
    });
  };

  const recheck = () =>
    run(async () => {
      if (await store.checkHardware()) say(t("settings.hardwareChanged"));
    });

  return (
    <div className="page narrow">
      <h1>{t("nav.settings")}</h1>

      <section>
        <h2>{t("settings.engines")}</h2>
        <p className="muted">{t("settings.enginesText")}</p>
        {engines.map((e) => (
          <div key={e.id} className="item">
            <div className="grow">
              <div>
                {e.adapter} {e.version}
              </div>
              <div className="path">{e.path}</div>
            </div>
            {e.active ? (
              <span className="muted">{t("settings.active")}</span>
            ) : (
              <button type="button" onClick={() => run(() => api.activateEngine(e.id))}>
                {t("settings.activate")}
              </button>
            )}
            <button type="button" onClick={() => run(() => api.removeEngine(e.id))}>
              {t("common.remove")}
            </button>
          </div>
        ))}
        <div className="row">
          {info?.adapters.map((a) => (
            <button key={a.id} type="button" onClick={() => addEngine(a.id)}>
              {t("settings.addEngine", { name: `${a.id}.exe` })}
            </button>
          ))}
        </div>
      </section>

      <section>
        <h2>{t("settings.folders")}</h2>
        {folders.length === 0 && <p className="muted">{t("settings.foldersEmpty")}</p>}
        {folders.map((f) => (
          <div key={f.id} className="item">
            <div className="path grow">{f.path}</div>
            <button
              type="button"
              onClick={() =>
                ask({
                  title: t("settings.folderConfirm"),
                  text: t("settings.folderConfirmText", { path: f.path }),
                  action: t("common.remove"),
                  run: () => void run(() => api.removeFolder(f.id)),
                })
              }
            >
              {t("common.remove")}
            </button>
          </div>
        ))}
      </section>

      <section>
        <div className="row between">
          <h2>{t("settings.hardware")}</h2>
          <button type="button" onClick={recheck}>
            {t("settings.hardwareCheck")}
          </button>
        </div>
        {hardware && (
          <dl>
            <dt>{t("settings.cpu")}</dt>
            <dd>
              {hardware.cpu}, {t("settings.threads", { count: hardware.threads })}
            </dd>
            <dt>{t("memory.ram")}</dt>
            <dd>{bytes(hardware.ram)}</dd>
            <dt>{t("settings.gpu")}</dt>
            <dd>
              {hardware.gpus.length === 0 && t("settings.noGpu")}
              {hardware.gpus.map((g) => (
                <div key={g.name}>
                  {g.name}, {g.dedicated ? bytes(g.vram) : t("settings.integrated")}
                </div>
              ))}
            </dd>
          </dl>
        )}
      </section>

      <section>
        <h2>{t("settings.appearance")}</h2>
        <fieldset className="segments" aria-label={t("settings.appearance")}>
          {THEMES.map((name) => (
            <label key={name}>
              <input
                type="radio"
                name="theme"
                checked={theme === name}
                onChange={() => setTheme(name)}
              />
              {t(`settings.theme.${name}`)}
            </label>
          ))}
        </fieldset>
      </section>

      <section>
        <h2>{t("settings.offline")}</h2>
        <p className="muted">{t("settings.offlineText")}</p>
        <FirewallLock />
      </section>

      <section>
        <h2>{t("settings.data")}</h2>
        <div className="path">{info?.data_dir}</div>
        <p className="muted">AnvilAI {info?.version}</p>
      </section>
    </div>
  );
}
