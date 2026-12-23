import { Button } from "@web/components/Button";
import { FileField } from "@web/components/FileField";
import { Icon } from "@web/components/Icon";
import { Failure } from "@web/components/Message";
import { type Chosen, chooseFile, chooseFolder, choosePlace, isApp } from "@web/device";
import type { Subject } from "@web/device/subject";
import { useTask } from "@web/engine/useTask";
import { formatSize } from "@web/files";
import type { FC } from "react";

type SubjectFieldProps = {
  label: string;
  hint?: string;
  subject: Subject | undefined;
  onChange: (subject: Subject | undefined) => void;
  /** The app can take a whole folder too. */
  withFolders?: boolean;
  /** What the app calls the folder for the result, when there is a result to save. */
  placeLabel?: string;
};

/** Takes a file in the browser, and a file or folder in the app. */
export const SubjectField: FC<SubjectFieldProps> = ({ subject, ...rest }) =>
  isApp ? (
    <ChosenField chosen={subject && "id" in subject ? subject : undefined} {...rest} />
  ) : (
    <FileField file={subject instanceof File ? subject : undefined} {...rest} />
  );

type ChosenFieldProps = Omit<SubjectFieldProps, "subject"> & { chosen: Chosen | undefined };

const ChosenField: FC<ChosenFieldProps> = ({
  label,
  hint,
  chosen,
  onChange,
  withFolders = false,
  placeLabel,
}) => {
  const task = useTask<void>();
  const busy = task.status === "busy";

  const choose = (ask: () => Promise<Chosen | null>) =>
    task.start(async () => {
      const next = await ask();
      if (next) onChange(next);
    });

  const changePlace = () =>
    task.start(async () => {
      const place = await choosePlace();
      if (chosen && place) onChange({ ...chosen, place });
    });

  return (
    <div className="flex flex-col gap-4">
      <fieldset
        aria-label={label}
        className={`flex flex-wrap items-center gap-3 rounded-[10px] border border-line bg-canvas px-3.5 ${
          chosen ? "py-3" : "min-h-32 border-dashed py-6"
        }`}
      >
        <span className={chosen ? "text-accent" : "text-muted"}>
          <Icon name={chosen?.isFolder ? "folder" : "file"} size={26} />
        </span>
        <span className="min-w-0 flex-1 basis-32">
          <span className="block font-extrabold wrap-anywhere">{chosen?.name ?? label}</span>
          <span className="hint">{chosen ? describe(chosen) : hint}</span>
        </span>
        {chosen ? (
          <Button
            disabled={busy}
            onClick={() => (withFolders ? onChange(undefined) : choose(chooseFile))}
          >
            Change
          </Button>
        ) : (
          <span className="flex flex-wrap gap-2">
            <Button disabled={busy} onClick={() => choose(chooseFile)}>
              Choose File
            </Button>
            {withFolders && (
              <Button disabled={busy} onClick={() => choose(chooseFolder)}>
                Choose Folder
              </Button>
            )}
          </span>
        )}
      </fieldset>
      {chosen && placeLabel && (
        <div className="flex flex-col gap-2">
          <p className="field-label">{placeLabel}</p>
          <div className="flex items-center gap-3 rounded-[10px] border border-line bg-canvas py-1 pr-2 pl-3.5">
            <span className="min-w-0 flex-1 font-mono text-sm wrap-anywhere">
              {chosen.place?.name ?? "No folder chosen yet"}
            </span>
            <Button
              variant="quiet"
              disabled={busy}
              aria-label={`${placeLabel} ${chosen.place ? "Another Folder" : "A Folder"}`}
              onClick={changePlace}
            >
              {chosen.place ? "Change" : "Choose"}
            </Button>
          </div>
        </div>
      )}
      {task.status === "failed" && <Failure error={task.error} />}
    </div>
  );
};

function describe({ isFolder, files, size }: Chosen): string {
  if (!isFolder) return formatSize(size);
  return `${files.toLocaleString()} ${files === 1 ? "file" : "files"}, ${formatSize(size)}`;
}
