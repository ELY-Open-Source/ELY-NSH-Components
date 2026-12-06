import { View } from "nsh";
import { Masonry } from "ely-nsh";

const notes = ["Dry", "Wider chorus", "Kick sits too far forward in the mix", "Try tape on the bass", "Pad", "Keep the verse sparse, let the lead breathe", "Less top end"];

export default function MasonryDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <Masonry label="Mood board" items={notes.map((body, i) => ({ title: "", value: String(i + 1).padStart(2, "0"), body }))} />
    </View>
  );
}
