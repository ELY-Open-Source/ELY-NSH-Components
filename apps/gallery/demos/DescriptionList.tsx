import { View } from "nsh";
import { DescriptionList } from "ely-nsh";

const terms = ["Sample rate", "Bit depth", "Channels", "Length", "Format"];
const values = ["48000 Hz", "24", "2", "03:12.480", "WAV"];

export default function DescriptionListDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <DescriptionList label="Recording" items={terms.map((term, i) => ({ term, value: values[i] }))} />
    </View>
  );
}
