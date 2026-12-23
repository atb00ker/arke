import { Button } from "@web/components/Button";
import { Choice } from "@web/components/Choice";
import { Failure, Warning } from "@web/components/Message";
import { NewPasswordField } from "@web/components/PasswordField";
import { FileResult, Result, TextResult } from "@web/components/Result";
import { SubjectField } from "@web/components/SubjectField";
import { isApp } from "@web/device";
import { isFolder, isReady, lockFile, type Outcome, type Subject } from "@web/device/subject";
import { run } from "@web/engine";
import { useTask } from "@web/engine/useTask";
import type { Effort, Protection } from "@web/engine/worker";
import { isConfirmed, type SavedKey, savedKeys } from "@web/keys/store";
import { ActionPage, type Content } from "@web/routes/ActionPage";
import { useDraft } from "@web/routes/drafts";
import { EFFORTS, preferences } from "@web/settings/preferences";
import { EFFORT_HINTS, useOpenSettings } from "@web/settings/SettingsDialog";
import { type FC, type ReactNode, useId, useState } from "react";

type Method = "password" | "locks";
type Locked = { content: string | Outcome; method: Method };

function labelOf(content: Content, file: Subject | undefined): string {
  if (content === "text") return "Lock Text";
  return file && isFolder(file) ? "Lock Folder" : "Lock File";
}

const LockPage: FC<{ content: Content }> = ({ content }) => {
  const [text, setText] = useDraft("lock");
  const [file, setFile] = useState<Subject>();
  const [method, setMethod] = useState<Method>("password");
  const [password, setPassword] = useState("");
  const [effort, setEffort] = useState<Effort>(preferences.get().effort);
  const [chosen, setChosen] = useState<string[]>([]);
  const locks = savedKeys.use().filter((key) => key.kind === "lock");
  const task = useTask<Locked>();
  // A lock that was chosen and then removed in Settings no longer counts.
  const chosenLocks = chosen.filter((lock) => locks.some((saved) => saved.publicKey === lock));

  const ready =
    (content === "text" ? text !== "" : isReady(file)) &&
    (method === "password" ? password !== "" : chosenLocks.length > 0);

  /** Every change makes an earlier result one of something else. */
  const changing =
    <Value,>(set: (value: Value) => void) =>
    (value: Value) => {
      task.reset();
      set(value);
    };

  const lock = () => {
    if (!ready || task.status === "busy") return;
    const protection: Protection =
      method === "password" ? { password, effort } : { locks: chosenLocks };
    task.start(async () => {
      if (content === "text") {
        return { content: await run("protectText", text, protection), method };
      }
      if (!file) throw new Error("no file");
      return { content: await lockFile(file, protection), method };
    });
  };

  return (
    <ActionPage
      action="lock"
      content={content}
      onSubmit={lock}
      main={
        <>
          {content === "text" ? (
            <TextToLock value={text} onChange={changing(setText)} />
          ) : (
            <FileToLock subject={file} onChange={changing(setFile)} />
          )}
          {task.status === "done" && <LockedResult locked={task.result} />}
        </>
      }
      side={
        <>
          <h2 className="panel-title">How To Lock It</h2>
          <fieldset className="flex flex-col gap-2">
            <legend className="field-label mb-2">Lock With</legend>
            <MethodOption
              title="A Password"
              checked={method === "password"}
              onChoose={() => changing(setMethod)("password")}
            >
              <NewPasswordField value={password} onChange={changing(setPassword)} />
            </MethodOption>
            <MethodOption
              title="A Key File"
              hint="Best for people you send things to often, and for yourself"
              checked={method === "locks"}
              onChoose={() => changing(setMethod)("locks")}
            >
              <LockChoice locks={locks} chosen={chosenLocks} onChange={changing(setChosen)} />
            </MethodOption>
          </fieldset>
          {method === "password" && (
            <Choice
              label="Protection Level"
              options={EFFORTS}
              value={effort}
              onChange={changing(setEffort)}
              hint={EFFORT_HINTS[effort]}
            />
          )}
          {task.status === "failed" && <Failure error={task.error} />}
          <Button
            type="submit"
            variant="main"
            large
            icon="lock"
            disabled={!ready || task.status === "busy"}
          >
            {task.status === "busy" ? "Locking…" : labelOf(content, file)}
          </Button>
        </>
      }
    />
  );
};

type FileToLockProps = {
  subject: Subject | undefined;
  onChange: (subject: Subject | undefined) => void;
};

const FileToLock: FC<FileToLockProps> = (field) => (
  <>
    <h2 className="panel-title">{isApp ? "Your File Or Folder" : "Your File"}</h2>
    <SubjectField
      {...field}
      label={isApp ? "File Or Folder To Lock" : "File To Lock"}
      withFolders
      placeLabel="Save The Locked File In"
    />
    <p className="hint">
      {isApp
        ? "The original is not changed. A folder becomes one locked file."
        : "The file itself is not changed. For a whole folder, use the Arke app."}
    </p>
  </>
);

const TextToLock: FC<{ value: string; onChange: (value: string) => void }> = ({
  value,
  onChange,
}) => {
  const id = useId();
  return (
    <>
      <div className="flex items-baseline justify-between gap-3">
        <h2 className="panel-title">
          <label htmlFor={id}>Your Text</label>
        </h2>
        <span className="text-[13px] text-muted">{value.length.toLocaleString()} Characters</span>
      </div>
      <textarea
        id={id}
        className="field min-h-[220px] resize-y leading-relaxed"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </>
  );
};

type MethodOptionProps = {
  title: string;
  hint?: string;
  checked: boolean;
  onChoose: () => void;
  children: ReactNode;
};

const MethodOption: FC<MethodOptionProps> = ({ title, hint, checked, onChoose, children }) => (
  <div
    className={`flex flex-col gap-3 rounded-[10px] border p-3.5 ${
      checked ? "border-accent bg-raised ring-1 ring-accent" : "border-line"
    }`}
  >
    <label className="flex items-center gap-2.5 font-extrabold">
      <input type="radio" name="method" checked={checked} onChange={onChoose} />
      {title}
    </label>
    {checked ? children : hint && <p className="hint">{hint}</p>}
  </div>
);

type LockChoiceProps = {
  locks: SavedKey[];
  chosen: string[];
  onChange: (chosen: string[]) => void;
};

const LockChoice: FC<LockChoiceProps> = ({ locks, chosen, onChange }) => {
  const openSettings = useOpenSettings();
  return (
    <div className="flex flex-col gap-2">
      <p className="hint">
        {locks.length === 0
          ? "To lock something for a person, you need the lock that belongs to their key file. Ask them for it, or make a key file for yourself."
          : "Who can open it? Each of them, with their own key file."}
      </p>
      {locks.map((lock) => (
        <label key={lock.publicKey} className="flex min-h-9 items-center gap-2.5">
          <input
            type="checkbox"
            checked={chosen.includes(lock.publicKey)}
            onChange={(event) =>
              onChange(
                event.target.checked
                  ? [...chosen, lock.publicKey]
                  : chosen.filter((publicKey) => publicKey !== lock.publicKey)
              )
            }
          />
          <span className="min-w-0 wrap-anywhere">
            {lock.name}
            {lock.owner === "me" && <span className="text-muted"> (You)</span>}
            {!isConfirmed(lock) && (
              <span className="block text-sm text-danger">Digits not compared yet</span>
            )}
          </span>
        </label>
      ))}
      <div className="flex flex-wrap gap-2">
        <Button onClick={() => openSettings("add-key")}>Add Someone's Lock</Button>
        <Button onClick={() => openSettings("make-lock")}>Make A Key File</Button>
      </div>
    </div>
  );
};

const LockedResult: FC<{ locked: Locked }> = ({ locked: { content, method } }) => (
  <Result title="Locked, Ready To Share">
    {typeof content === "string" ? (
      <TextResult text={content} fileName="message.age" />
    ) : (
      <FileResult outcome={content} />
    )}
    <div className="text-sm">
      <p className="font-extrabold">To Open It, They Need</p>
      <ul className="mt-1 list-inside list-disc text-muted">
        <li>{typeof content === "string" ? "This text" : "This file"}, sent any way</li>
        <li>
          {method === "password"
            ? "The password, sent another way, such as a phone call"
            : "Their own key file"}
        </li>
        <li>Arke, on any device</li>
      </ul>
    </div>
    <Warning>
      {method === "password"
        ? "If the password is lost, nobody can unlock it, not even Arke."
        : "If the key file is lost, nobody can unlock it, not even Arke."}
    </Warning>
  </Result>
);

export default LockPage;
