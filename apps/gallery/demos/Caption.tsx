import { View } from "nsh";
import { Caption } from "ely-nsh";

export default function CaptionDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Caption text="Locked to the master clock" />
    </View>
  );
}
