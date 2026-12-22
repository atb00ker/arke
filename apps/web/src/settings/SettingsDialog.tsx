import { Button } from "@web/components/Button";
import { Choice } from "@web/components/Choice";
import { Icon } from "@web/components/Icon";
import { AddKey } from "@web/keys/AddKey";
import { KeyList } from "@web/keys/KeyList";
import { MakeKey } from "@web/keys/MakeKey";
import { choosePreferences, EFFORTS, preferences, THEMES } from "@web/settings/preferences";
import {
  createContext,
  type FC,
  type PropsWithChildren,
  useContext,
  useEffect,
  useRef,
  useState,
} from "react";

const SECTIONS = { general: "General", keys: "Keys", about: "About" } as const;
type Section = keyof typeof SECTIONS;
export type SettingsView = Section | "make-lock" | "make-signer" | "add-key";

export const EFFORT_HINTS = {
  faster: "For an old phone, on your side or theirs.",
  balanced: "Good for almost everything. Opens in about a second.",
  stronger: "Needs a computer with 1 GB of free memory, also to open it.",
};

const OpenSettings = createContext<(view: SettingsView) => void>(() => {});

/** Opens Settings at one of its views. */
export const useOpenSettings = () => useContext(OpenSettings);

export const SettingsProvider: FC<PropsWithChildren> = ({ children }) => {
  const [view, setView] = useState<SettingsView>();
  return (
    <OpenSettings value={setView}>
      {children}
      {view && <SettingsDialog view={view} onView={setView} onClose={() => setView(undefined)} />}
    </OpenSettings>
  );
};

type SettingsDialogProps = {
  view: SettingsView;
  onView: (view: SettingsView) => void;
  onClose: () => void;
};

const SettingsDialog: FC<SettingsDialogProps> = ({ view, onView, onClose }) => {
  const dialog = useRef<HTMLDialogElement>(null);
  const section: Section = view in SECTIONS ? (view as Section) : "keys";

  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-label="Settings"
      data-accent="protect"
      onClose={onClose}
      className="m-auto max-h-[calc(100dvh-24px)] w-[calc(100%-24px)] max-w-[980px] overflow-hidden rounded-[18px] border border-line bg-surface p-0 text-fg shadow-2xl backdrop:bg-black/65"
    >
      <div className="flex max-h-[calc(100dvh-26px)] flex-col sm:min-h-[520px] sm:flex-row">
        <nav
          aria-label="Settings Sections"
          className="flex shrink-0 flex-wrap items-center gap-1 border-b border-line p-3 sm:w-[220px] sm:flex-col sm:flex-nowrap sm:items-stretch sm:border-r sm:border-b-0 sm:py-5"
        >
          <h1 className="flex-1 px-3 font-display text-xl font-bold sm:flex-none sm:pb-3">
            Settings
          </h1>
          <Button
            aria-label="Close Settings"
            className="order-1 sm:order-last sm:mt-auto"
            onClick={() => dialog.current?.close()}
          >
            <Icon name="close" />
            <span className="max-sm:hidden">Close</span>
          </Button>
          <div className="order-2 flex w-full gap-1 sm:order-none sm:flex-col">
            {(Object.keys(SECTIONS) as Section[]).map((name) => (
              <button
                type="button"
                key={name}
                aria-current={name === section ? "true" : undefined}
                onClick={() => onView(name)}
                className={`min-h-11 rounded-lg px-3.5 text-left text-[15px] ${
                  name === section ? "bg-raised font-extrabold text-accent" : "hover:bg-raised"
                }`}
              >
                {SECTIONS[name]}
              </button>
            ))}
          </div>
        </nav>
        <div className="min-w-0 flex-1 overflow-y-auto p-4 sm:p-6">
          {view === "general" && <General />}
          {view === "about" && <About />}
          {view === "keys" && (
            <KeyList
              onMakeLock={() => onView("make-lock")}
              onMakeSigner={() => onView("make-signer")}
              onAdd={() => onView("add-key")}
            />
          )}
          {view === "make-lock" && <MakeKey kind="lock" onDone={() => onView("keys")} />}
          {view === "make-signer" && (
            <div data-accent="sign">
              <MakeKey kind="signer" onDone={() => onView("keys")} />
            </div>
          )}
          {view === "add-key" && <AddKey onDone={() => onView("keys")} />}
        </div>
      </div>
    </dialog>
  );
};

const General: FC = () => {
  const { theme, effort } = preferences.use();
  return (
    <div className="flex max-w-md flex-col gap-6">
      <h2 className="panel-title">General</h2>
      <Choice
        label="Theme"
        options={THEMES}
        value={theme}
        onChange={(chosen) => choosePreferences({ theme: chosen })}
      />
      <Choice
        label="Usual Protection Level"
        options={EFFORTS}
        value={effort}
        onChange={(chosen) => choosePreferences({ effort: chosen })}
        hint={EFFORT_HINTS[effort]}
      />
    </div>
  );
};

const About: FC = () => (
  <div className="flex max-w-prose flex-col gap-3">
    <h2 className="panel-title">About Arke</h2>
    <p>
      Arke protects and signs messages and files on your device. It has no account, sends nothing
      anywhere and does not count its visitors.
    </p>
    <p>
      What you protect also opens without Arke, with programs other people made. No outside expert
      has reviewed Arke yet.
    </p>
    <p>
      <a
        className="font-bold text-accent underline"
        href="https://github.com/atb00ker/arke"
        target="_blank"
        rel="noreferrer"
      >
        Source Code And License
      </a>
    </p>
  </div>
);
