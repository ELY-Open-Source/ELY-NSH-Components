import { View } from "nsh";
import { Truncate } from "ely-nsh";

export default function TruncateDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Truncate text="Bounced the full mix at 48 kHz, 24 bit, with the kick and bass printed to separate stems for the mastering pass." />
    </View>
  );
}
