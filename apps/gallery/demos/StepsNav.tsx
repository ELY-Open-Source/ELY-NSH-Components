import { signal, View } from "nsh";
import { StepsNav } from "ely-nsh";

export default function StepsNavDemo() {
  const at = signal(2);
  return (
    <View class="w-full max-w-[720px]">
      <StepsNav label="Session progress" steps={["Setup", "Record", "Mix", "Bounce"]} current={at()} onSelect={({ value }) => at.set(value)} />
    </View>
  );
}
