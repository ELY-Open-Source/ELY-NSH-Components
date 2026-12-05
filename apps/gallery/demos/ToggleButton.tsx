import { signal, View } from "nsh";
import { ToggleButton } from "ely-nsh";

export default function ToggleButtons() {
  const loop = signal(false);
  const sync = signal(true);
  const mute = signal(false);
  return (
    <View class="flex-row flex-wrap items-center justify-center gap-4">
      <ToggleButton label="Loop" pressed={loop()} onChange={({ pressed }) => loop.set(pressed)} />
      <ToggleButton label="Sync" pressed={sync()} onChange={({ pressed }) => sync.set(pressed)} />
      <ToggleButton label="Mute" variant="ghost" pressed={mute()} onChange={({ pressed }) => mute.set(pressed)} />
    </View>
  );
}
