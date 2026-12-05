import { View } from "nsh";
import { StatusDot } from "ely-nsh";

export default function StatusDotDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <StatusDot label="Sync link" status="active" />
    </View>
  );
}
