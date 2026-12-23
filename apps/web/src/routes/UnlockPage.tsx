import { Button } from "@web/components/Button";
import { Icon } from "@web/components/Icon";
import { Failure } from "@web/components/Message";
import { PasswordField } from "@web/components/PasswordField";
import { FileResult, Result, TextResult } from "@web/components/Result";
import { SubjectField } from "@web/components/SubjectField";
import { TextFileButton } from "@web/components/TextFileButton";
import { isPhone } from "@web/device";
import {
  fileNeedsKeyFile,
  isReady,
  type Outcome,
  type Subject,
  unlockFile,
} from "@web/device/subject";
import { run } from "@web/engine";
import { type Task, useReading, useTask } from "@web/engine/useTask";
import type { Secret } from "@web/engine/worker";
import { type ChosenKeyFile, KeyFileField } from "@web/keys/KeyFileField";
import { ActionPage, type Content } from "@web/routes/ActionPage";
import { useDraft } from "@web/routes/drafts";
import { type FC, useId, useState } from "react";

type Opened = string | Outcome;

const WRONG_SECRETS = {
  WRONG_PASSWORD: {
    title: "That Password Did Not Unlock It",
    checks: [
      "Capital letters and spaces count.",
      "Ask the sender which password they used for this one.",
      "Check that this is the latest copy they sent.",
    ],
  },
  WRONG_KEY_FILE: {
    title: "That Key File Did Not Unlock It",
    checks: [
      "Look for another key file of yours.",
      "Ask the sender to compare the digits of the lock they used with yours, in Keys.",
    ],
  },
};

function toSecret(given: string | ChosenKeyFile | undefined): Secret | undefined {
  if (!given) return undefined;
  if (typeof given === "string") return { password: given };
  return { keyFile: { text: given.text, password: given.password } };
}

const UnlockPage: FC<{ content: Content }> = ({ content }) => {
  const [text, setText] = useDraft("unlock");
  const [file, setFile] = useState<Subject>();
  const [password, setPassword] = useState("");
  const [keyFile, setKeyFile] = useState<ChosenKeyFile>();
  const task = useTask<Opened>();

  const subject = content === "text" ? text.trim() : file;
  const needsKeyFile = useReading(
    subject
      ? () =>
          typeof subject === "string" ? run("textNeedsKeyFile", subject) : fileNeedsKeyFile(subject)
      : undefined,
    subject
  );
  const withKeyFile = needsKeyFile.value === true;
  const secret = withKeyFile ? toSecret(keyFile) : toSecret(password);
  const ready =
    needsKeyFile.value !== undefined &&
    secret !== undefined &&
    (typeof subject === "string" || isReady(subject));

  const changing =
    <Value,>(set: (value: Value) => void) =>
    (value: Value) => {
      task.reset();
      set(value);
    };

  const unlock = () => {
    if (!ready || !secret || !subject || task.status === "busy") return;
    task.start(async () => {
      if (typeof subject === "string") return run("openText", subject, secret);
      return unlockFile(subject, secret);
    });
  };

  return (
    <ActionPage
      action="unlock"
      content={content}
      onSubmit={unlock}
      main={
        <>
          {content === "text" ? (
            <LockedText value={text} onChange={changing(setText)} />
          ) : (
            <>
              <h2 className="panel-title">Locked File</h2>
              <SubjectField
                label="File To Unlock"
                hint="Its name usually ends in .age"
                subject={file}
                onChange={changing(setFile)}
                placeLabel="Unlock Into"
              />
            </>
          )}
          {needsKeyFile.value !== undefined && (
            <p className="text-sm">
              <span className="text-muted">Locked With </span>
              <b>{withKeyFile ? "A Key File" : "A Password"}</b>
            </p>
          )}
          {needsKeyFile.error && <Failure error={needsKeyFile.error} />}
          {task.status === "done" ? (
            <OpenedResult opened={task.result} />
          ) : (
            !isPhone && (
              <p className="flex min-h-36 items-center justify-center gap-3 rounded-[10px] border border-dashed border-line p-4 text-muted">
                <Icon name="lock" size={20} />
                The unlocked {content} will show here
              </p>
            )
          )}
        </>
      }
      side={
        <>
          <h2 className="panel-title">Unlock It</h2>
          {withKeyFile ? (
            <KeyFileField label="Your Key File" value={keyFile} onChange={changing(setKeyFile)} />
          ) : (
            <PasswordField
              label="Password"
              value={password}
              onChange={changing(setPassword)}
              invalid={task.status === "failed" && task.error.code === "WRONG_PASSWORD"}
            />
          )}
          <UnlockButton content={content} task={task} ready={ready} />
          <p className="hint border-t border-line pt-4">
            Unlocking happens on this device. The {withKeyFile ? "key file" : "password"} and the{" "}
            {content} never leave it.
          </p>
        </>
      }
    />
  );
};

type UnlockButtonProps = { content: Content; task: Task<Opened>; ready: boolean };

/** The button, below what went wrong the last time it was used. */
const UnlockButton: FC<UnlockButtonProps> = ({ content, task, ready }) => {
  const wrong =
    task.status === "failed" && task.error.code
      ? WRONG_SECRETS[task.error.code as keyof typeof WRONG_SECRETS]
      : undefined;
  const label = wrong ? "Try Again" : content === "text" ? "Unlock Text" : "Unlock File";

  return (
    <>
      {task.status === "failed" && (
        <Failure title={wrong?.title} error={task.error}>
          {wrong && <p>Nothing was changed. Try as many times as you need.</p>}
        </Failure>
      )}
      {wrong && (
        <div className="text-[15px]">
          <p className="font-extrabold">Things To Check</p>
          <ol className="mt-1 list-inside list-decimal text-muted">
            {wrong.checks.map((check) => (
              <li key={check}>{check}</li>
            ))}
          </ol>
        </div>
      )}
      <Button
        type="submit"
        variant="main"
        large
        icon="unlock"
        disabled={!ready || task.status === "busy"}
      >
        {task.status === "busy" ? "Unlocking…" : label}
      </Button>
    </>
  );
};

const LockedText: FC<{ value: string; onChange: (value: string) => void }> = ({
  value,
  onChange,
}) => {
  const id = useId();
  const [refused, setRefused] = useState<string>();

  const change = (text: string) => {
    setRefused(undefined);
    onChange(text);
  };

  const paste = async () => {
    try {
      change(await navigator.clipboard.readText());
    } catch {
      setRefused("Arke may not read the clipboard here. Go into the box and paste there.");
    }
  };

  return (
    <>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h2 className="panel-title">
          <label htmlFor={id}>Locked Text</label>
        </h2>
        <div className="flex gap-2">
          <Button onClick={paste}>Paste</Button>
          <TextFileButton label="Open A File" onText={change} onRefuse={setRefused} />
        </div>
      </div>
      {refused && (
        <p role="alert" className="text-sm text-danger">
          {refused}
        </p>
      )}
      <textarea
        id={id}
        className="field min-h-[180px] resize-y font-mono text-[13px]! leading-relaxed break-all"
        value={value}
        spellCheck={false}
        placeholder="Paste all of it, from the first line to the last. Other words around it do no harm."
        onChange={(event) => change(event.target.value)}
      />
    </>
  );
};

const OpenedResult: FC<{ opened: Opened }> = ({ opened }) => (
  <Result title="Unlocked">
    {typeof opened === "string" ? (
      <TextResult text={opened} fileName="message.txt" code={false} />
    ) : (
      <>
        <FileResult outcome={opened} />
        {"blob" in opened && opened.isFolder && (
          <p className="hint">
            This is a whole folder, as one .tar file. Most computers unpack it with a double click.
          </p>
        )}
      </>
    )}
  </Result>
);

export default UnlockPage;
