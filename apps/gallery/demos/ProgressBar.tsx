import { View } from "nsh";
import { ProgressBar } from "ely-nsh";

export default function ProgressBarDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <ProgressBar label="Exporting" value={64} />
    </View>
  );
}
