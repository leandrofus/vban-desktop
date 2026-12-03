import { invoke } from "@tauri-apps/api/core";
import { ArrowDownToLine, ArrowUpFromLine, Play, Plus, Radio, Settings2 } from "lucide-react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ReceiveStrip } from "./components/ReceiveStrip";
import { SendStrip } from "./components/SendStrip";
import { LANGS, resolveLang, translations, type Lang } from "./i18n";
import type { AppState, Config, FoundDevice, Incoming } from "./types";

type Tab = "send" | "receive";

export function App() {
  const [appState, setAppState] = useState<AppState | null>(null);
  const [draft, setDraft] = useState<Config | null>(null);
  const [savedJson, setSavedJson] = useState<string>("");
  const [tab, setTab] = useState<Tab>("receive");
  const [showSettings, setShowSettings] = useState(false);
  const [expandedKey, setExpandedKey] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [searching, setSearching] = useState(false);
  const [foundDevices, setFoundDevices] = useState<FoundDevice[]>([]);
  const dirtyRef = useRef(false);
  const initializedTab = useRef(false);

  const lang: Lang = resolveLang(draft?.language ?? appState?.config.language);
  const t = translations[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const dirty = useMemo(() => {
    if (!draft) return false;
    return JSON.stringify(draft) !== savedJson;
  }, [draft, savedJson]);

  useEffect(() => {
    dirtyRef.current = dirty;
  }, [dirty]);

  const poll = useCallback(async () => {
    try {
      const next = await invoke<AppState>("get_state");
      setAppState(next);
      const nextJson = JSON.stringify(next.config);
      if (!dirtyRef.current) {
        setDraft(next.config);
        setSavedJson(nextJson);
      } else {
        setSavedJson(nextJson);
      }
      if (!initializedTab.current) {
        initializedTab.current = true;
        setTab(next.config.send.length > 0 && next.config.receive.length === 0 ? "send" : "receive");
      }
    } catch (err) {
      setMessage(String(err));
    }
  }, []);

  useEffect(() => {
    poll();
    const id = window.setInterval(poll, 200);
    return () => window.clearInterval(id);
  }, [poll]);

  const persist = useCallback(async (nextConfig: Config) => {
    try {
      await invoke("save_config", { config: nextConfig });
      setDraft(nextConfig);
      setSavedJson(JSON.stringify(nextConfig));
      setMessage(null);
    } catch (err) {
      setMessage(String(err));
    }
  }, []);

  const handleStartDaemon = async () => {
    try {
      await invoke("start_daemon");
      setMessage(null);
    } catch (err) {
      setMessage(String(err));
    }
  };

  const handleSearch = async () => {
    setSearching(true);
    setMessage(t.searchingLan);
    try {
      const found = await invoke<FoundDevice[]>("discover_devices");
      setFoundDevices(found);
      setMessage(found.length === 0 ? t.noLanDevices : t.foundDevices(found.length));
    } catch (err) {
      setMessage(String(err));
    } finally {
      setSearching(false);
    }
  };

  const handleQuickToggleLang = () => {
    if (!draft) return;
    const nextLang: Lang = LANGS[(LANGS.indexOf(lang) + 1) % LANGS.length];
    const nextConfig: Config = { ...draft, language: nextLang };
    if (dirty) {
      setDraft(nextConfig);
    } else {
      persist(nextConfig);
    }
  };

  if (!appState || !draft) {
    return (
      <div className="rack-shell" style={{ alignItems: "center", justifyContent: "center" }}>
        <span className="mono" style={{ color: "var(--ink-3)", fontSize: 12 }}>
          {t.loading}
        </span>
      </div>
    );
  }

  const status = appState.status;
  const devices = status?.devices ?? [];
  const incomingWaiting: Incoming[] = (status?.incoming ?? []).filter((i) => !i.accepted);
  const enabledSend = draft.send.filter((s) => s.enabled).length;
  const enabledReceive = draft.receive.filter((r) => r.enabled).length;

  const serviceLed = !status
    ? "led-off"
    : status.error
      ? "led-err"
      : "led-on";

  const addSend = () => {
    let base = (appState.hostname || "Stream").replace(/[^!-~]/g, "").slice(0, 14) || "Stream";
    if (draft.send.some((s) => s.stream === base)) {
      base = `${base}-${draft.send.length + 1}`.slice(0, 16);
    }
    const next: Config = {
      ...draft,
      send: [
        ...draft.send,
        {
          stream: base,
          to: "",
          capture: "",
          rate: 48000,
          channels: 2,
          format: "i16",
          enabled: true,
        },
      ],
    };
    setDraft(next);
    setExpandedKey(`send-${next.send.length - 1}`);
  };

  const addReceive = () => {
    const name = `Stream${draft.receive.length + 1}`;
    const next: Config = {
      ...draft,
      receive: [
        ...draft.receive,
        {
          stream: name,
          from: "",
          mode: "playback",
          output: "",
          latency_ms: 60,
          enabled: true,
        },
      ],
    };
    setDraft(next);
    setExpandedKey(`receive-${next.receive.length - 1}`);
  };

  const patchIncoming = (inc: Incoming) => {
    const filtered = draft.receive.filter((r) => r.stream !== inc.stream);
    const next: Config = {
      ...draft,
      receive: [
        ...filtered,
        {
          stream: inc.stream,
          from: inc.from,
          mode: "playback",
          output: "",
          latency_ms: 60,
          enabled: true,
        },
      ],
    };
    persist(next);
  };

  return (
    <div className="rack-shell">
      <header className="rack-header">
        <div className="brand-cluster">
          <div className="brand-mark" aria-hidden="true">
            <svg width="18" height="18" viewBox="0 0 64 64">
              <circle cx="32" cy="32" r="28" fill="none" stroke="#f5a623" strokeWidth="4.5" />
              <circle cx="32" cy="32" r="17" fill="none" stroke="#f5a623" strokeWidth="4" opacity="0.7" />
              <circle cx="32" cy="32" r="7" fill="#f5a623" />
            </svg>
          </div>
          <div>
            <div className="brand-title">VBAN Desktop</div>
            <div className="service-pill mono">
              <span className={`led ${serviceLed}`} />
              {status
                ? status.error
                  ? t.serviceError
                  : `UDP ${appState.config.port}`
                : t.serviceStopped}
            </div>
          </div>
        </div>

        <nav className="bus-tabs" aria-label={t.audioDirection}>
          <button
            type="button"
            className={`bus-tab${tab === "receive" ? " active" : ""}`}
            onClick={() => setTab("receive")}
          >
            <ArrowDownToLine size={14} />
            {t.receiveTab}
            <span className="tab-count">
              {enabledReceive}/{draft.receive.length}
            </span>
          </button>
          <button
            type="button"
            className={`bus-tab${tab === "send" ? " active" : ""}`}
            onClick={() => setTab("send")}
          >
            <ArrowUpFromLine size={14} />
            {t.sendTab}
            <span className="tab-count">
              {enabledSend}/{draft.send.length}
            </span>
          </button>
        </nav>

        <div className="header-actions">
          {!status && (
            <button type="button" className="btn btn-primary" onClick={handleStartDaemon}>
              <Play size={13} />
              {t.startService}
            </button>
          )}
          <button
            type="button"
            className="btn mono"
            onClick={handleQuickToggleLang}
            aria-label={t.switchLanguageTitle}
            title={t.switchLanguageTitle}
            style={{ padding: "0 9px", fontSize: 11, fontWeight: 600 }}
          >
            {lang.toUpperCase()}
          </button>
          <button
            type="button"
            className={`btn btn-icon${showSettings ? " btn-primary" : ""}`}
            onClick={() => setShowSettings((v) => !v)}
            aria-label={t.generalSettings}
            title={t.generalSettings}
          >
            <Settings2 size={15} />
          </button>
        </div>
      </header>

      <main className="rack-body">
        {status?.error && <div className="alert-bar">{status.error}</div>}
        {appState.config_error && <div className="alert-bar">{appState.config_error}</div>}
        {message && (
          <div
            className="alert-bar"
            style={{
              borderColor: "var(--amber-border)",
              background: "var(--amber-dim)",
              color: "var(--ink-1)",
            }}
          >
            {message}
          </div>
        )}

        {showSettings && (
          <section className="settings-card">
            <span className="section-label">{t.nodeSettings}</span>
            <div className="field-grid">
              <label className="field">
                <span className="field-label">{t.visibleName}</span>
                <input
                  type="text"
                  className="jack-input"
                  value={draft.name}
                  onChange={(e) => setDraft({ ...draft, name: e.target.value })}
                />
              </label>
              <label className="field">
                <span className="field-label">{t.udpListenPort}</span>
                <input
                  type="number"
                  min={1}
                  max={65535}
                  className="jack-input mono"
                  value={draft.port}
                  onChange={(e) =>
                    setDraft({
                      ...draft,
                      port: Math.max(1, Math.min(65535, Number(e.target.value) || 6980)),
                    })
                  }
                />
              </label>
              <label className="field field-full">
                <span className="field-label">{t.languageLabel}</span>
                <select
                  className="jack-select"
                  value={draft.language ?? ""}
                  onChange={(e) => setDraft({ ...draft, language: e.target.value })}
                >
                  <option value="">{t.languageAuto}</option>
                  <option value="en">English</option>
                  <option value="es">Español</option>
                  <option value="ru">Русский</option>
                </select>
              </label>
            </div>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={draft.discoverable}
                onChange={(e) => setDraft({ ...draft, discoverable: e.target.checked })}
              />
              {t.discoverableLabel}
            </label>
          </section>
        )}

        {tab === "receive" && (
          <>
            {incomingWaiting.length > 0 && (
              <section className="radar-panel">
                <div className="radar-title">
                  <Radio size={14} />
                  {t.incomingUnconfigured}
                </div>
                {incomingWaiting.map((inc) => (
                  <div key={`${inc.stream}-${inc.from}`} className="radar-item">
                    <div className="radar-info">
                      <span className="radar-name">{inc.stream}</span>
                      <span className="radar-meta mono">
                        {inc.from} · {inc.rate} Hz · {inc.channels} ch
                      </span>
                    </div>
                    <button
                      type="button"
                      className="btn btn-primary"
                      onClick={() => patchIncoming(inc)}
                    >
                      {t.receiveNow}
                    </button>
                  </div>
                ))}
              </section>
            )}

            <div className="section-bar">
              <span className="section-label">{t.receiveChannels}</span>
              <button type="button" className="btn" onClick={addReceive}>
                <Plus size={14} />
                {t.addReceive}
              </button>
            </div>

            {draft.receive.length === 0 ? (
              <div className="empty-bay">
                <strong>{t.noReceiveTitle}</strong>
                <p>{t.noReceiveDesc}</p>
              </div>
            ) : (
              draft.receive.map((r, i) => {
                const key = `receive-${i}`;
                const savedIdx = appState.config.receive.findIndex(
                  (x) => x.stream === r.stream && x.from === r.from
                );
                const streamStatus = savedIdx >= 0 ? status?.streams[savedIdx] : undefined;
                return (
                  <ReceiveStrip
                    key={key}
                    stream={r}
                    status={streamStatus}
                    devices={devices}
                    platform={appState.platform}
                    expanded={expandedKey === key}
                    t={t}
                    onToggleExpand={() => setExpandedKey(expandedKey === key ? null : key)}
                    onToggleEnabled={(enabled) => {
                      const next = {
                        ...draft,
                        receive: draft.receive.map((item, idx) =>
                          idx === i ? { ...item, enabled } : item
                        ),
                      };
                      persist(next);
                    }}
                    onChange={(updated) =>
                      setDraft({
                        ...draft,
                        receive: draft.receive.map((item, idx) => (idx === i ? updated : item)),
                      })
                    }
                    onRemove={() => {
                      const next = {
                        ...draft,
                        receive: draft.receive.filter((_, idx) => idx !== i),
                      };
                      if (expandedKey === key) setExpandedKey(null);
                      persist(next);
                    }}
                  />
                );
              })
            )}
          </>
        )}

        {tab === "send" && (
          <>
            <div className="section-bar">
              <span className="section-label">{t.sendChannels}</span>
              <button type="button" className="btn" onClick={addSend}>
                <Plus size={14} />
                {t.addSend}
              </button>
            </div>

            {draft.send.length === 0 ? (
              <div className="empty-bay">
                <strong>{t.noSendTitle}</strong>
                <p>{t.noSendDesc}</p>
              </div>
            ) : (
              draft.send.map((s, i) => {
                const key = `send-${i}`;
                const savedIdx = appState.config.send.findIndex((x) => x.stream === s.stream);
                const streamStatus =
                  savedIdx >= 0
                    ? status?.streams[appState.config.receive.length + savedIdx]
                    : undefined;
                return (
                  <SendStrip
                    key={key}
                    stream={s}
                    status={streamStatus}
                    devices={devices}
                    platform={appState.platform}
                    sampleRates={appState.sample_rates}
                    sampleFormats={appState.sample_formats}
                    maxChannels={appState.max_channels}
                    expanded={expandedKey === key}
                    searching={searching}
                    foundDevices={foundDevices}
                    t={t}
                    onToggleExpand={() => setExpandedKey(expandedKey === key ? null : key)}
                    onToggleEnabled={(enabled) => {
                      const next = {
                        ...draft,
                        send: draft.send.map((item, idx) =>
                          idx === i ? { ...item, enabled } : item
                        ),
                      };
                      persist(next);
                    }}
                    onChange={(updated) =>
                      setDraft({
                        ...draft,
                        send: draft.send.map((item, idx) => (idx === i ? updated : item)),
                      })
                    }
                    onRemove={() => {
                      const next = {
                        ...draft,
                        send: draft.send.filter((_, idx) => idx !== i),
                      };
                      if (expandedKey === key) setExpandedKey(null);
                      persist(next);
                    }}
                    onSearch={handleSearch}
                  />
                );
              })
            )}
          </>
        )}
      </main>

      {dirty && (
        <footer className="save-bar">
          <span className="save-bar-text">{t.unsavedChanges}</span>
          <div className="save-bar-actions">
            <button
              type="button"
              className="btn btn-ghost"
              onClick={() => {
                setDraft(appState.config);
                setMessage(null);
              }}
            >
              {t.discard}
            </button>
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => persist(draft)}
            >
              {t.applyChanges}
            </button>
          </div>
        </footer>
      )}
    </div>
  );
}
