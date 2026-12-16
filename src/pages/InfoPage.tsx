import { Check, Copy } from "lucide-react";
import { useRef, useState } from "react";
import { GUIDE, GUIDE_DATE, type GuideLink, type GuideSection, type GuideTopic } from "../guide";
import { t } from "../i18n";
import { useStore } from "../state";

export function InfoPage() {
  const [active, setActive] = useState<GuideTopic["id"]>("general");
  const page = useRef<HTMLDivElement>(null);
  const topic = GUIDE.find((g) => g.id === active);
  if (!topic) return null;

  return (
    <div className="page narrow guide" ref={page}>
      <h1>{t("nav.info")}</h1>
      <nav className="row" aria-label={t("guide.topics")}>
        {GUIDE.map(({ id }) => (
          <button
            key={id}
            type="button"
            className="tab"
            aria-current={id === topic.id ? "true" : undefined}
            onClick={() => {
              setActive(id);
              page.current?.scrollTo(0, 0);
            }}
          >
            {t(`guide.${id}`)}
          </button>
        ))}
      </nav>

      {topic.sections.map((s) => (
        <Section key={s.title} section={s} />
      ))}

      {topic.models && (
        <section>
          <h2>{t("guide.models")}</h2>
          <p className="muted">{topic.modelsText}</p>
          {topic.models.map((m) => (
            <div key={m.name} className="item guide-model">
              <div className="row between">
                <h3>{m.name}</h3>
                <span className="muted">{m.size}</span>
              </div>
              <p>{m.text}</p>
              <Links links={m.links} />
            </div>
          ))}
        </section>
      )}

      {topic.more?.map((s) => (
        <Section key={s.title} section={s} />
      ))}

      <p className="help">{t("guide.note", { date: GUIDE_DATE })}</p>
    </div>
  );
}

function Section({ section }: { section: GuideSection }) {
  return (
    <section>
      <h2>{section.title}</h2>
      {section.text?.map((p) => (
        <p key={p}>{p}</p>
      ))}
      {section.list && (
        <ul>
          {section.list.map((item) => (
            <li key={item}>{item}</li>
          ))}
        </ul>
      )}
      {section.links && <Links links={section.links} />}
    </section>
  );
}

/** Die App öffnet keine fremden Seiten, deshalb lassen sich Adressen nur kopieren. */
function Links({ links }: { links: GuideLink[] }) {
  const { say } = useStore();
  const [copied, setCopied] = useState<string | null>(null);

  const copy = async (url: string) => {
    try {
      await navigator.clipboard.writeText(url);
      setCopied(url);
    } catch {
      say(t("guide.copyFailed", { url }));
    }
  };

  return (
    <div className="guide-links">
      {links.map(({ label, url }) => (
        <div key={url} className="guide-link">
          <div className="grow">
            <div>{label}</div>
            <div className="path">{url}</div>
          </div>
          <button
            type="button"
            aria-label={`${t("guide.copy")}: ${label}`}
            onClick={() => copy(url)}
          >
            {copied === url ? <Check size={16} aria-hidden /> : <Copy size={16} aria-hidden />}
            {t(copied === url ? "guide.copied" : "guide.copy")}
          </button>
        </div>
      ))}
    </div>
  );
}
