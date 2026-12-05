import { signal, View } from "nsh";
import { Label, StepIndicator } from "ely-nsh";

const steps = ["Record", "Edit", "Mix", "Bounce"];

export default function StepIndicatorDemo() {
  const at = signal(2);
  return (
    <View class="w-full max-w-[480px] gap-6">
      <StepIndicator count={steps.length} current={at()} onSelect={({ step }) => at.set(step)} />
      <Label text={steps[at() - 1]} />
    </View>
  );
}
