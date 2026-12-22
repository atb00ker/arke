type ChoiceProps<Value extends string> = {
  label: string;
  options: readonly Value[];
  value: Value;
  onChange: (value: Value) => void;
  hint?: string;
};

/** A few options next to each other, of which one is chosen. */
export function Choice<Value extends string>({
  label,
  options,
  value,
  onChange,
  hint,
}: ChoiceProps<Value>) {
  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="field-label mb-2">{label}</legend>
      <div className="flex overflow-hidden rounded-[10px] border border-line">
        {options.map((option) => (
          <label
            key={option}
            className={`flex min-h-11 flex-1 items-center justify-center border-r border-line text-sm capitalize last:border-r-0 has-focus-visible:outline-2 has-focus-visible:-outline-offset-4 has-focus-visible:outline-current ${
              option === value ? "bg-accent font-extrabold text-on-accent" : "font-semibold"
            }`}
          >
            <input
              type="radio"
              name={label}
              className="sr-only"
              checked={option === value}
              onChange={() => onChange(option)}
            />
            {option}
          </label>
        ))}
      </div>
      {hint && <p className="hint">{hint}</p>}
    </fieldset>
  );
}
