import { Button } from "@web/components/Button";
import { Failure } from "@web/components/Message";
import { FileResult, Result, TextResult } from "@web/components/Result";
import { SubjectField } from "@web/components/SubjectField";
import type { Done } from "@web/device";
import { isReady, type Subject, signFile } from "@web/device/subject";
import { run } from "@web/engine";
import { useTask } from "@web/engine/useTask";
import { type ChosenKeyFile, KeyFileField } from "@web/keys/KeyFileField";
import { formatDate } from "@web/keys/store";
import { ActionPage, type Content } from "@web/routes/ActionPage";
import { useDraft } from "@web/routes/drafts";
import { useOpenSettings } from "@web/settings/SettingsDialog";
import { type FC, useId, useState } from "react";

const SignPage: FC<{ content: Content }> = ({ content }) => {
  const textId = useId();
  const noteId = useId();
  const openSettings = useOpenSettings();
  const [text, setText] = useDraft("sign");
  const [file, setFile] = useState<Subject>();
  const [key, setKey] = useState<ChosenKeyFile>();
  const [note, setNote] = useState(() => `Signed on ${formatDate(new Date())}`);
  const task = useTask<string | Done>();

  const ready = key !== undefined && (content === "text" ? text !== "" : isReady(file));

  const changing =
    <Value,>(set: (value: Value) => void) =>
    (value: Value) => {
      task.reset();
      set(value);
    };

  const sign = () => {
    if (!key || !ready || task.status === "busy") return;
    const secret = { text: key.text, password: key.password };
    task.start(async () => {
      if (content === "text") return run("sign", new Blob([text]), secret, note);
      if (!file) throw new Error("no file");
      return signFile(file, secret, note);
    });
  };

  return (
    <ActionPage
      action="sign"
      content={content}
      onSubmit={sign}
      main={
        <>
          {content === "text" ? (
            <>
              <h2 className="panel-title">
                <label htmlFor={textId}>Text To Sign</label>
              </h2>
              <textarea
                id={textId}
                className="field min-h-[220px] resize-y leading-relaxed"
                value={text}
                onChange={(event) => changing(setText)(event.target.value)}
              />
            </>
          ) : (
            <>
              <h2 className="panel-title">File To Sign</h2>
              <SubjectField
                label="File To Sign"
                subject={file}
                onChange={changing(setFile)}
                placeLabel="Save The Signature In"
              />
              <p className="hint">
                The file itself is not changed. You get a small signature file to send with it.
              </p>
            </>
          )}
          {task.status === "done" && (
            <Result title="Signed">
              {typeof task.result === "string" ? (
                <TextResult
                  text={task.result}
                  fileName={`${file && content === "file" ? file.name : "message.txt"}.minisig`}
                />
              ) : (
                <FileResult outcome={task.result} />
              )}
              <p className="hint">
                {content === "text"
                  ? "Send the text and this signature. The text has to arrive exactly as it is here, also its spaces and line breaks."
                  : "Send the file and this signature file."}
              </p>
            </Result>
          )}
        </>
      }
      side={
        <>
          <h2 className="panel-title text-accent">How To Sign It</h2>
          <KeyFileField label="Your Signing Key" value={key} onChange={changing(setKey)} />
          {!key && (
            <Button variant="quiet" onClick={() => openSettings("make-signer")}>
              Make A Signing Key
            </Button>
          )}
          <label htmlFor={noteId} className="field-label">
            Note
          </label>
          <input
            id={noteId}
            className="field -mt-2"
            value={note}
            onChange={(event) => changing(setNote)(event.target.value)}
          />
          <p className="hint -mt-2">Signed too, and shown to whoever checks. Can be empty.</p>
          <p className="rounded-[10px] border border-line bg-canvas p-3.5 text-sm text-muted">
            <b className="text-fg">To check your signature</b>, people need the {content}, the
            signature and the public part of your signing key. You share that part from Keys.
          </p>
          {task.status === "failed" && <Failure error={task.error} />}
          <Button
            type="submit"
            variant="main"
            large
            icon="sign"
            disabled={!ready || task.status === "busy"}
          >
            {task.status === "busy" ? "Signing…" : content === "text" ? "Sign Text" : "Sign File"}
          </Button>
        </>
      }
    />
  );
};

export default SignPage;
