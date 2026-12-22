import { Button } from "@web/components/Button";
import { Digits } from "@web/components/Digits";
import { TextFileButton } from "@web/components/TextFileButton";
import { run } from "@web/engine";
import { useReading } from "@web/engine/useTask";
import { findKey, saveKey } from "@web/keys/store";
import { type FC, type FormEvent, useId, useState } from "react";

const FOUND = {
  lock: "This is a lock. You can protect things for its owner.",
  signer: "This is a public signing key. You can check what its owner signed.",
};

export const AddKey: FC<{ onDone: () => void }> = ({ onDone }) => {
  const nameId = useId();
  const textId = useId();
  const [name, setName] = useState("");
  const [text, setText] = useState("");
  const [refused, setRefused] = useState<string>();
  const publicKey = text.trim();
  const { value: found, error } = useReading(
    publicKey ? () => run("readPublicKey", publicKey) : undefined,
    publicKey
  );
  const known = findKey(publicKey);

  const add = (confirmed: boolean) => {
    if (!found || known || !name.trim()) return;
    const now = new Date().toISOString();
    saveKey({
      publicKey,
      kind: found.kind,
      name: name.trim(),
      owner: "other",
      checkCode: found.checkCode,
      savedOn: now,
      confirmedOn: confirmed ? now : null,
    });
    onDone();
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    add(false);
  };

  return (
    <form className="flex flex-col gap-4" onSubmit={submit}>
      <h2 className="panel-title">Add Someone's Key</h2>
      <p className="hint">
        Ask them for their lock, to protect things for them, or for the public part of their signing
        key, to check what they signed. Both are safe to send.
      </p>
      <label htmlFor={nameId} className="field-label">
        Who Is It From
      </label>
      <input
        id={nameId}
        className="field -mt-2"
        value={name}
        maxLength={60}
        required
        pattern=".*\S.*"
        onChange={(event) => setName(event.target.value)}
      />
      <div className="flex flex-wrap items-center justify-between gap-2">
        <label htmlFor={textId} className="field-label">
          Their Lock Or Public Signing Key
        </label>
        <TextFileButton
          label="Open A File"
          onText={(content) => {
            setRefused(undefined);
            setText(content);
          }}
          onRefuse={setRefused}
        />
      </div>
      <textarea
        id={textId}
        rows={4}
        className="field font-mono text-[13px]! break-all"
        value={text}
        required
        spellCheck={false}
        onChange={(event) => setText(event.target.value)}
      />
      {(refused || error) && (
        <p role="alert" className="text-sm text-danger">
          {refused ?? error?.message}
        </p>
      )}
      {known && <p role="alert">You already have this key, as {known.name}.</p>}
      {found && !known && (
        <>
          <p>{FOUND[found.kind]}</p>
          <p className="hint">
            Call them and compare these digits with the ones Arke shows them. If they are the same,
            nobody swapped the key on the way.
          </p>
          <Digits code={found.checkCode} />
        </>
      )}
      <div className="flex flex-wrap gap-2">
        <Button
          variant="main"
          disabled={!found || Boolean(known) || !name.trim()}
          onClick={() => add(true)}
        >
          They Match
        </Button>
        <Button type="submit" disabled={!found || Boolean(known)}>
          Add, Compare Later
        </Button>
        <Button onClick={onDone}>Cancel</Button>
      </div>
    </form>
  );
};
