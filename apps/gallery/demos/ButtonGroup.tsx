import { signal, View } from "nsh";
import { ButtonGroup, ToggleButton } from "ely-nsh";

const RANGES = ["Day", "Week", "Month"];

export default function ButtonGroups() {
  const range = signal("Week");
  return (
    <View class="items-center gap-9">
      <ButtonGroup label="Range">
        {RANGES.map((name) => (
          <ToggleButton label={name} pressed={range() === name} onChange={() => range.set(name)} />
        ))}
      </ButtonGroup>
      <ButtonGroup label="Range" variant="tight">
        {RANGES.map((name) => (
          <ToggleButton label={name} variant="ghost" size="small" pressed={range() === name} onChange={() => range.set(name)} />
        ))}
      </ButtonGroup>
    </View>
  );
}
