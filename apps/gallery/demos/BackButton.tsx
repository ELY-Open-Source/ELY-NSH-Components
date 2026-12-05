import { View } from "nsh";
import { BackButton } from "ely-nsh";

export default function BackButtonDemo() {
  return (
    <View class="w-full max-w-[480px] flex-row gap-6">
      <BackButton />
      <BackButton label="Sessions" />
    </View>
  );
}
