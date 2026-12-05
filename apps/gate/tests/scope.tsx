import { mount, reduceMotion, View } from "nsh";
import { Oscilloscope } from "ely-nsh";

const TAU = Math.PI * 2;
const samples = Array.from({ length: 128 }, (_, i) => {
  const t = (i / 128) * TAU;
  return Math.sin(t) + Math.sin(3 * t) / 3;
});

function Fixture() {
  return (
    <View class="flex-1 items-center justify-center">
      <Oscilloscope label="S" samples={samples} />
    </View>
  );
}

// The bench reads whether reduced motion would land its animations at once.
console.log(`@@bench motion ${reduceMotion() ? "reduced" : "full"}`);

mount(Fixture);
