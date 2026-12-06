import { View } from "nsh";
import { KpiStrip } from "ely-nsh";

const items = [
  ["Takes", "42", "+6"],
  ["Stems", "18", "+2"],
  ["Length", "3:42", "-0:08"],
  ["Peak", "-3 dB", "+0.4"],
].map(([label, value, delta]) => ({ label, value, delta }));

export default function KpiStripDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <KpiStrip label="Session stats" items={items} />
    </View>
  );
}
