import { signal, View } from "nsh";
import { Label, PageDots } from "ely-nsh";

export default function PageDotsDemo() {
  const at = signal(1);
  return (
    <View class="w-full max-w-[480px] gap-6">
      <Label text="Presets" />
      <PageDots count={5} current={at()} onSelect={({ step }) => at.set(step)} />
    </View>
  );
}
