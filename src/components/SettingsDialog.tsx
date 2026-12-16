import { Settings, X } from "lucide-react";
import { type ReactNode, useId, useRef } from "react";
import { t } from "../i18n";

interface Props {
  title: string;
  note?: string;
  children: ReactNode;
}

/** Zahnrad, das selten gebrauchte Einstellungen in einem eigenen Fenster öffnet. */
export function SettingsDialog({ title, note, children }: Props) {
  const id = useId();
  const dialog = useRef<HTMLDialogElement>(null);
  return (
    <>
      <button
        type="button"
        className="icon"
        aria-label={title}
        title={title}
        aria-haspopup="dialog"
        onClick={() => dialog.current?.showModal()}
      >
        <Settings size={18} />
      </button>
      {/* Der Inhalt bleibt eingebaut, damit auch Esc eine angefangene Eingabe noch speichert. */}
      <dialog ref={dialog} className="settings-dialog" aria-labelledby={id}>
        <div className="row between">
          <h2 id={id}>{title}</h2>
          <button
            type="button"
            className="icon"
            aria-label={t("common.close")}
            title={t("common.close")}
            onClick={() => dialog.current?.close()}
          >
            <X size={18} />
          </button>
        </div>
        <p className="muted small note">{note}</p>
        <div className="settings-body">{children}</div>
      </dialog>
    </>
  );
}
