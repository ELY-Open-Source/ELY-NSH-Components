import { signal, View } from "nsh";
import { FieldSet, RadioGroup } from "ely-nsh";

export default function FieldSetDemo() {
  const v = signal("WAV");
  return (
    <View class="w-full max-w-[480px]">
      <FieldSet legend="Bounce format">
        <RadioGroup options={["WAV", "FLAC", "MP3"]} value={v()} onChange={({ value }) => v.set(value)} />
      </FieldSet>
    </View>
  );
}
