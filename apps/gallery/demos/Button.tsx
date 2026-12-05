import { signal, View } from "nsh";
import { Button } from "ely-nsh";

export default function Buttons() {
  const saved = signal(0);
  return (
    <View class="items-center gap-9">
      <View class="flex-row flex-wrap items-center justify-center gap-4">
        <Button label="Save" variant="primary" onPress={() => saved.set(saved() + 1)} />
        <Button label="Cancel" />
        <Button label="Reset" variant="ghost" />
      </View>
      <View class="flex-row flex-wrap items-center justify-center gap-4">
        <Button label="Details" size="small" />
        <Button label="Details" />
        <Button label="Details" size="large" />
        <Button label="Details" disabled />
      </View>
    </View>
  );
}
