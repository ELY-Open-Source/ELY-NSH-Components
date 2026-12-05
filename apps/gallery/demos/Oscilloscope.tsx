import { View } from "nsh";
import { Oscilloscope } from "ely-nsh";

const TAU = Math.PI * 2;
const sine = Array.from({ length: 64 }, (_, i) => Math.sin((i / 64) * TAU));
const harmonic = Array.from({ length: 128 }, (_, i) => {
  const t = (i / 128) * TAU;
  return Math.sin(t) + Math.sin(3 * t) / 3 + Math.sin(5 * t) / 5;
});

export default function Scopes() {
  return (
    <View class="flex-row flex-wrap items-start justify-center gap-6">
      <Oscilloscope label="SINE" samples={sine} />
      <Oscilloscope label="HARMONIC" samples={harmonic} rate={0.5} cycles={3} />
    </View>
  );
}
