import { View } from "nsh";
import { ConsentForm } from "ely-nsh";

export default function ConsentFormDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <ConsentForm text="Your stems are stored for 30 days and shared only with people you invite." label="I accept the terms" />
    </View>
  );
}
