import { useEffect, useState } from "react";
import type { Project } from "../types";
import { TerminalPane } from "./TerminalPane";
import { TermIcon } from "./Sidebar";

type Props = {
  project: Project;
  running: boolean;
  since?: number;
  showTerm: boolean;
  onToggle: () => void;
  onToggleTerm: () => void;
  onEdit: () => void;
  onDelete: () => void;
};

function Uptime({ since }: { since?: number }) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!since) return;
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, [since]);
  if (!since) return <>—</>;
  const s = Math.max(0, Math.floor((now - since) / 1000));
  const pad = (n: number) => String(n).padStart(2, "0");
  return <>{pad(Math.floor(s / 3600))}:{pad(Math.floor((s % 3600) / 60))}:{pad(s % 60)}</>;
}

export function Detail({ project, running, since, showTerm, onToggle, onToggleTerm, onEdit, onDelete }: Props) {
  return (
    <main className="detail">
      <div className="detail-head">
        <div className="titles">
          <div className="title-row">
            <h1>{project.name}</h1>
            {project.lang && <span className="badge big">{project.lang}</span>}
            <span className={"pill" + (running ? " on" : "")}>{running ? "Running" : "Stopped"}</span>
          </div>
          <span className="mono muted path-line">{project.dir}</span>
        </div>
        <div className="head-actions">
          <button type="button" className={"btn big " + (running ? "stop" : "go")} onClick={onToggle}>
            {running ? "Stop" : "Run"}
          </button>
          <button type="button" className="btn big" onClick={onToggleTerm}>
            <TermIcon />
            {showTerm ? "Hide terminal" : "Show terminal"}
          </button>
        </div>
      </div>

      <div className="facts">
        <div className="fact"><div className="eyebrow">Command</div><div className="mono">{project.cmd}</div></div>
        <div className="fact"><div className="eyebrow">Folder</div><div className="mono ellipsis" title={project.dir}>{project.dir}</div></div>
        <div className="fact"><div className="eyebrow">Uptime</div><div className="mono"><Uptime since={running ? since : undefined} /></div></div>
      </div>

      {showTerm ? (
        <TerminalPane id={project.id} name={project.name} running={running} />
      ) : (
        <section className="hidden-note">
          <b>Terminal is hidden</b>
          <span>{running ? `${project.name} keeps running in the background.` : `${project.name} is not running.`}</span>
        </section>
      )}

      <div className="foot">
        <button type="button" className="link" onClick={onEdit}>Edit project</button>
        <button type="button" className="link danger" onClick={onDelete}>Remove from list</button>
      </div>
    </main>
  );
}
