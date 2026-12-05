import { signal, View } from "nsh";
import { RadioCard } from "ely-nsh";

export default function RadioCardDemo() {
  const v = signal("FLAC");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <RadioCard label="Format" options={["WAV", "FLAC", "MP3"]} details={["24 bit 48 kHz", "24 bit 96 kHz", "320 kbps"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
