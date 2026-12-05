import { signal, View } from "nsh";
import { FormWizard, TextField } from "ely-nsh";

const fields = ["Session name", "Input source", "Bounce format"];

export default function FormWizardDemo() {
  const step = signal(1);
  return (
    <View class="w-full max-w-[560px]">
      <FormWizard
        steps={["Setup", "Record", "Export"]}
        current={step()}
        onNext={() => step.set(step() + 1)}
        onBack={() => step.set(step() - 1)}
        onSelect={({ step: s }) => step.set(s)}
        onFinish={() => step.set(1)}
      >
        <TextField label={fields[step() - 1]} />
      </FormWizard>
    </View>
  );
}
