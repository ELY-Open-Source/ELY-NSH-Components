import { View, signal } from "nsh";
import { Scrubber } from "ely-nsh";

export default function ScrubberDemo() {
  const at = signal(74);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Scrubber label="Track position" value={at()} max={212}
        onChange={({ value }) => at.set(value)} />
    </View>
  );
}
