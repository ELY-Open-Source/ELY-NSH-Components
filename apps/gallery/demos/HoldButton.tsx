import { signal, View } from "nsh";
import { HoldButton } from "ely-nsh";

export default function HoldButtons() {
  const confirmed = signal(0);
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-4">
      <HoldButton label="Erase" onConfirm={() => confirmed.set(confirmed() + 1)} />
      <HoldButton label="Reset" variant="bar" />
    </View>
  );
}
