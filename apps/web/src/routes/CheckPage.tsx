import { Button } from "@web/components/Button";
import { Digits } from "@web/components/Digits";
import { Icon } from "@web/components/Icon";
import { Failure } from "@web/components/Message";
import { SubjectField } from "@web/components/SubjectField";
import { TextFileButton } from "@web/components/TextFileButton";
import { checkFile, type Subject } from "@web/device/subject";
import { run } from "@web/engine";
import { useTask } from "@web/engine/useTask";
import { confirmKey, isConfirmed, type SavedKey, savedKeys } from "@web/keys/store";
import { ActionPage, type Content } from "@web/routes/ActionPage";
import { useDraft } from "@web/routes/drafts";
import { useOpenSettings } from "@web/settings/SettingsDialog";
import { type FC, useId, useState } from "react";

const CheckPage: FC<{ content: Content }> = ({ content }) => {
  const textId = useId();
  const signatureId = useId();
  const [text, setText] = useDraft("check");
  const [file, setFile] = useState<Subject>();
  const [signature, setSignature] = useState("");
  const [refused, setRefused] = useState<string>();
  const [chosen, setChosen] = useState("");
  const task = useTask<{ note: string; publicKey: string }>();

  const signers = savedKeys.use().filter((key) => key.kind === "signer");
  // With a single key there is nothing to choose.
  const signer =
    signers.find((key) => key.publicKey === chosen) ??
    (signers.length === 1 ? signers[0] : undefined);
  const subject = content === "text" ? text : file;
  const ready = Boolean(subject && signature.trim() && signer);

  const changing =
    <Value,>(set: (value: Value) => void) =>
    (value: Value) => {
      task.reset();
      set(value);
    };

  const check = () => {
    if (!subject || !signer || !ready || task.status === "busy") return;
    const { publicKey } = signer;
    task.start(async () => {
      const note =
        typeof subject === "string"
          ? await run("check", new Blob([subject]), signature, publicKey)
          : await checkFile(subject, signature, publicKey);
      return { note, publicKey };
    });
  };

  return (
    <ActionPage
      action="check"
      content={content}
      onSubmit={check}
      main={
        <>
          {content === "text" ? (
            <>
              <h2 className="panel-title">
                <label htmlFor={textId}>Text To Check</label>
              </h2>
              <textarea
                id={textId}
                className="field min-h-36 resize-y leading-relaxed"
                value={text}
                onChange={(event) => changing(setText)(event.target.value)}
              />
            </>
          ) : (
            <>
              <h2 className="panel-title">File And Signature</h2>
              <SubjectField label="File To Check" subject={file} onChange={changing(setFile)} />
            </>
          )}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <label htmlFor={signatureId} className="field-label">
              Signature
            </label>
            <TextFileButton
              label="Open A File"
              onText={(found) => {
                setRefused(undefined);
                changing(setSignature)(found);
              }}
              onRefuse={setRefused}
            />
          </div>
          {refused && (
            <p role="alert" className="text-sm text-danger">
              {refused}
            </p>
          )}
          <textarea
            id={signatureId}
            rows={4}
            className="field font-mono text-[13px]! break-all"
            value={signature}
            spellCheck={false}
            placeholder="Paste the signature, or open the file ending in .minisig"
            onChange={(event) => changing(setSignature)(event.target.value)}
          />
          {/* Removing a key in Settings can change the signer after the check. */}
          {task.status === "done" && signer?.publicKey === task.result.publicKey && (
            <Good signer={signer} note={task.result.note} />
          )}
          {task.status === "failed" && (
            <Failure
              title={
                task.error.code === "CHANGED" || task.error.code === "WRONG_SIGNER"
                  ? "Signature Is Not Good"
                  : undefined
              }
              error={task.error}
            />
          )}
        </>
      }
      side={
        <>
          <SignerChoice
            signers={signers}
            value={signer?.publicKey ?? ""}
            onChange={changing(setChosen)}
          />
          <Button
            type="submit"
            variant="main"
            large
            icon="shield"
            disabled={!ready || task.status === "busy"}
          >
            {task.status === "busy" ? "Checking…" : "Check Signature"}
          </Button>
          {signer && !isConfirmed(signer) && <ConfirmSigner signer={signer} />}
        </>
      }
    />
  );
};

type SignerChoiceProps = {
  signers: SavedKey[];
  value: string;
  onChange: (publicKey: string) => void;
};

const SignerChoice: FC<SignerChoiceProps> = ({ signers, value, onChange }) => {
  const id = useId();
  const openSettings = useOpenSettings();
  return (
    <>
      <h2 className="panel-title text-accent">
        <label htmlFor={id}>Who Should Have Signed It?</label>
      </h2>
      {signers.length > 0 ? (
        <select
          id={id}
          className="field min-h-11"
          value={value}
          onChange={(event) => onChange(event.target.value)}
        >
          <option value="" disabled>
            Choose
          </option>
          {signers.map((key) => (
            <option key={key.publicKey} value={key.publicKey}>
              {key.name}
              {key.owner === "me" ? " (You)" : ""}
            </option>
          ))}
        </select>
      ) : (
        <p className="hint">You need the public part of their signing key. Ask them for it once.</p>
      )}
      <Button onClick={() => openSettings("add-key")}>Add Someone's Key</Button>
    </>
  );
};

const Good: FC<{ signer: SavedKey; note: string }> = ({ signer, note }) => (
  <div role="status" className="rounded-xl border border-ok-line bg-ok-surface p-5">
    <p className="flex items-center gap-3 font-display text-[22px] font-bold text-ok">
      <Icon name="check" size={28} strokeWidth={3} />
      Signature Is Good
    </p>
    <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-3 gap-y-1.5 text-[15px] wrap-anywhere">
      <dt className="font-extrabold">Signed With</dt>
      <dd>
        {signer.owner === "me" ? "Your key" : "The key of"} {signer.name}
        {!isConfirmed(signer) && ", which you have not confirmed"}
      </dd>
      <dt className="font-extrabold">Changed Since</dt>
      <dd>No, not a single byte</dd>
      {note && (
        <>
          <dt className="font-extrabold">Their Note</dt>
          <dd>{note}</dd>
        </>
      )}
    </dl>
  </div>
);

const ConfirmSigner: FC<{ signer: SavedKey }> = ({ signer }) => (
  <div className="flex flex-col gap-3 border-t border-line pt-4">
    <p className="font-extrabold">Is The Key Really From {signer.name}?</p>
    <p className="hint">
      Arke can only tell that the signature fits the key. Call them and compare these digits once.
    </p>
    <Digits code={signer.checkCode} />
    <Button onClick={() => confirmKey(signer.publicKey)}>They Match</Button>
  </div>
);

export default CheckPage;
