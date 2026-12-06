import { View } from "nsh";
import { StatCard } from "ely-nsh";

export default function StatCardDemo() {
  return (
    <View class="w-full max-w-[320px]">
      <StatCard label="Peak level" value="-3.2 dB" delta="+0.4" />
    </View>
  );
}
