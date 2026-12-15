import { Component, type ReactNode } from "react";
import { t } from "../i18n";

interface Props {
  children: ReactNode;
}

/** Fängt Darstellungsfehler ab, damit nie die ganze Oberfläche verschwindet. */
export class ErrorBoundary extends Component<Props, { error: unknown }> {
  state = { error: null };

  static getDerivedStateFromError(error: unknown) {
    return { error };
  }

  render() {
    if (this.state.error === null) return this.props.children;
    return (
      <div className="empty" role="alert">
        <h1>{t("crash.title")}</h1>
        <p className="path">{String(this.state.error)}</p>
        <button type="button" onClick={() => this.setState({ error: null })}>
          {t("crash.retry")}
        </button>
      </div>
    );
  }
}
