import { useEffect, useState } from "react";
import { api } from "../api";
import { t } from "../i18n";
import { useStore } from "../state";
import type { Firewall } from "../types";

export function FirewallLock() {
  const { engines, run } = useStore();
  const [firewall, setFirewall] = useState<Firewall | null>(null);
  const [busy, setBusy] = useState(false);

  // Nach jeder Änderung an den Engines neu lesen: Eine neue ist noch nicht gesperrt.
  useEffect(() => {
    if (engines) api.firewall().then(setFirewall, () => setFirewall(null));
  }, [engines]);

  if (!firewall) return null;
  const blocked = firewall.targets.filter((target) => target.blocked).length;
  const complete = blocked === firewall.targets.length;

  const change = async (enabled: boolean) => {
    setBusy(true);
    await run(async () => setFirewall(await api.setFirewall(enabled)));
    setBusy(false);
  };

  return (
    <>
      <h3>{t("firewall.title")}</h3>
      <p className="muted">{t("firewall.text")}</p>
      {!firewall.active && <p className="hint">{t("firewall.off")}</p>}
      {firewall.targets.map((target) => (
        <div key={target.path} className="item">
          <div className="path grow">{target.path}</div>
          <span className={target.blocked ? undefined : "muted"}>
            {t(target.blocked ? "firewall.blocked" : "firewall.open")}
          </span>
        </div>
      ))}
      <div className="row">
        {!complete && (
          <button type="button" disabled={busy} onClick={() => change(true)}>
            {t(busy ? "firewall.waiting" : blocked > 0 ? "firewall.update" : "firewall.enable")}
          </button>
        )}
        {blocked > 0 && (
          <button type="button" disabled={busy} onClick={() => change(false)}>
            {t(busy && complete ? "firewall.waiting" : "firewall.disable")}
          </button>
        )}
      </div>
    </>
  );
}
