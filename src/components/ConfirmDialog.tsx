import { useEffect, useRef } from "react";
import { t } from "../i18n";
import { useStore } from "../state";

export function ConfirmDialog() {
  const { question, ask } = useStore();
  const dialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    if (question) dialog.current?.showModal();
    else dialog.current?.close();
  }, [question]);

  return (
    <dialog ref={dialog} onClose={() => ask(null)} aria-labelledby="question">
      {question && (
        <>
          <h2 id="question">{question.title}</h2>
          <p>{question.text}</p>
          <div className="row end">
            <button type="button" onClick={() => ask(null)}>
              {t("common.cancel")}
            </button>
            <button
              type="button"
              className="primary"
              onClick={() => {
                ask(null);
                question.run();
              }}
            >
              {question.action}
            </button>
          </div>
        </>
      )}
    </dialog>
  );
}
