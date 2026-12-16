import React, { useState } from 'react';
import { createRoot } from 'react-dom/client';
import './style.css';

type Section = 'Overview' | 'EDR' | 'SIEM' | 'Detections' | 'Devices' | 'Policies' | 'AI';

const sections: Section[] = ['Overview', 'EDR', 'SIEM', 'Detections', 'Devices', 'Policies', 'AI'];

const moduleDetails: Record<Exclude<Section, 'Overview'>, { description: string; capabilities: string[]; emptyTitle: string; emptyText: string }> = {
  EDR: {
    description: 'Endpoint visibility, agent health, and response workflows.',
    capabilities: ['Endpoint inventory', 'Process and activity telemetry', 'Response action audit'],
    emptyTitle: 'No endpoint agents connected',
    emptyText: 'Agent enrollment and operating-system telemetry are not implemented yet.',
  },
  SIEM: {
    description: 'A central place to explore security events and investigate alerts.',
    capabilities: ['Event ingestion', 'Normalized event search', 'Alert triage'],
    emptyTitle: 'No security events to display',
    emptyText: 'The dashboard is not connected to the API yet, so no live events or alerts are shown.',
  },
  Detections: {
    description: 'Review detection rules and the alerts they produce.',
    capabilities: ['Deterministic starter rules', 'Rule match explanations', 'Alert severity'],
    emptyTitle: 'Detection activity is not connected',
    emptyText: 'Live rule matches and alerts will appear here after the API and dashboard are integrated.',
  },
  Devices: {
    description: 'Manage enrolled devices and review their connectivity.',
    capabilities: ['Device enrollment', 'Last-seen status', 'Organization assignment'],
    emptyTitle: 'No devices connected',
    emptyText: 'Device enrollment and authenticated agent identity are not available in this milestone.',
  },
  Policies: {
    description: 'A future home for organization and device security policies.',
    capabilities: ['Policy inventory', 'Version history', 'Signed policy delivery'],
    emptyTitle: 'Policy management is not available yet',
    emptyText: 'Policy delivery and enforcement are planned, but are not implemented in the current foundation.',
  },
  AI: {
    description: 'A planned space for explainable, resource-aware local analysis.',
    capabilities: ['Local inference roadmap', 'Explainable results', 'On-demand model loading'],
    emptyTitle: 'No AI analysis is running',
    emptyText: 'AI inference is a roadmap item and is not active in this milestone.',
  },
};

function App() {
  const [activeSection, setActiveSection] = useState<Section>('Overview');
  const details = activeSection === 'Overview' ? null : moduleDetails[activeSection];

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">K</div>
          <div>
            <strong>KAVACH 360</strong>
            <span>SECURITY PLATFORM</span>
          </div>
        </div>

        <p className="nav-label">WORKSPACE</p>
        <nav aria-label="Main navigation">
          {sections.map((section) => (
            <button
              className={`nav-item${activeSection === section ? ' active' : ''}`}
              key={section}
              onClick={() => setActiveSection(section)}
              aria-current={activeSection === section ? 'page' : undefined}
            >
              <span className="nav-icon" aria-hidden="true">{section === 'Overview' ? '⌂' : section.slice(0, 1)}</span>
              <span>{section === 'EDR' ? 'Endpoint security' : section === 'AI' ? 'AI roadmap' : section}</span>
              {section === 'SIEM' && <span className="nav-tag">CORE</span>}
            </button>
          ))}
        </nav>

        <div className="sidebar-bottom">
          <div className="connection-indicator"><span /> Preview environment</div>
          <p>Milestone 1 foundation</p>
        </div>
      </aside>

      <main className="main-content">
        <header className="topbar">
          <div>
            <p className="breadcrumb">KAVACH 360 <span>/</span> {activeSection.toUpperCase()}</p>
            <h1>{activeSection === 'Overview' ? 'Security overview' : activeSection}</h1>
          </div>
          <div className="topbar-right">
            <span className="preview-badge"><span /> UI PREVIEW · NO LIVE DATA</span>
            <div className="user-avatar" aria-label="Local preview">K</div>
          </div>
        </header>

        {activeSection === 'Overview' ? (
          <Overview onSelect={setActiveSection} />
        ) : (
          <ModulePage section={activeSection} details={details!} />
        )}

        <footer className="page-footer">
          Preview only. Security events are illustrative until authenticated enrollment, OS collectors, and live dashboard integration are implemented.
        </footer>
      </main>
    </div>
  );
}

function Overview({ onSelect }: { onSelect: (section: Section) => void }) {
  const modules = sections.filter((section): section is Exclude<Section, 'Overview'> => section !== 'Overview');

  return (
    <div className="page-body">
      <section className="welcome-panel">
        <div className="welcome-copy">
          <p className="eyebrow">DEFENSIVE SECURITY OPERATIONS</p>
          <h2>One platform.<br />Multiple layers of defense.</h2>
          <p>Choose a module to explore the KAVACH 360 platform areas. This preview does not report real device or security status.</p>
          <button className="primary-button" onClick={() => onSelect('SIEM')}>Open SIEM <span aria-hidden="true">→</span></button>
        </div>
        <div className="orbit" aria-hidden="true">
          <div className="orbit-ring ring-one" />
          <div className="orbit-ring ring-two" />
          <div className="orbit-core">K<span>360</span></div>
          <i className="orbit-dot dot-one" /><i className="orbit-dot dot-two" /><i className="orbit-dot dot-three" />
        </div>
      </section>

      <section className="status-grid" aria-label="Connection status">
        <StatusCard label="Endpoints" value="Not connected" detail="Agent enrollment pending" tone="blue" />
        <StatusCard label="SIEM events" value="Not connected" detail="Live event feed unavailable" tone="cyan" />
        <StatusCard label="Alert pipeline" value="Not connected" detail="API integration pending" tone="purple" />
      </section>

      <div className="section-heading">
        <div><p className="eyebrow">PLATFORM</p><h2>Security modules</h2></div>
        <span className="section-count">06 MODULES</span>
      </div>

      <section className="module-grid" aria-label="Security modules">
        {modules.map((section, index) => (
          <button className="module-card" key={section} onClick={() => onSelect(section)}>
            <span className={`module-symbol symbol-${index}`} aria-hidden="true">{section.slice(0, 1)}</span>
            <span className="module-card-copy">
              <strong>{section === 'EDR' ? 'Endpoint security' : section === 'AI' ? 'AI roadmap' : section}</strong>
              <span>{moduleDetails[section].description}</span>
              <small>OPEN MODULE <span aria-hidden="true">↗</span></small>
            </span>
            <span className="card-arrow" aria-hidden="true">→</span>
          </button>
        ))}
      </section>
    </div>
  );
}

function StatusCard({ label, value, detail, tone }: { label: string; value: string; detail: string; tone: string }) {
  return (
    <article className="status-card">
      <div className={`status-mark ${tone}`} aria-hidden="true" />
      <div><span className="status-label">{label}</span><strong>{value}</strong><small>{detail}</small></div>
      <span className="status-pill">PREVIEW</span>
    </article>
  );
}

function ModulePage({ section, details }: { section: Exclude<Section, 'Overview'>; details: { description: string; capabilities: string[]; emptyTitle: string; emptyText: string } }) {
  return (
    <div className="page-body module-page">
      <section className="module-intro">
        <div className={`large-module-symbol symbol-${sections.indexOf(section) - 1}`} aria-hidden="true">{section.slice(0, 1)}</div>
        <div><p className="eyebrow">{section.toUpperCase()} MODULE</p><h2>{section === 'EDR' ? 'Endpoint security' : section === 'AI' ? 'AI roadmap' : section}</h2><p>{details.description}</p></div>
        <span className="coming-soon">FOUNDATION PREVIEW</span>
      </section>

      <section className="capability-panel">
        <div className="section-heading compact"><div><p className="eyebrow">CAPABILITIES</p><h2>Module components</h2></div></div>
        <div className="capability-grid">
          {details.capabilities.map((capability, index) => (
            <article className="capability-card" key={capability}>
              <span className="capability-number">0{index + 1}</span>
              <strong>{capability}</strong>
              <span className="capability-state"><i /> Planned integration</span>
            </article>
          ))}
        </div>
      </section>

      <section className="empty-state">
        <div className="empty-icon" aria-hidden="true"><span /></div>
        <p className="eyebrow">NO LIVE DATA</p>
        <h2>{details.emptyTitle}</h2>
        <p>{details.emptyText}</p>
      </section>
    </div>
  );
}

createRoot(document.getElementById('root')!).render(<React.StrictMode><App /></React.StrictMode>);
