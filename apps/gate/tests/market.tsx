import { mount, reduceMotion, View } from "nsh";
import Market from "../../gallery/demos/DataTable";

function Fixture() {
  return (
    <View class="flex-1 p-6">
      <Market />
    </View>
  );
}

// The bench reads whether reduced motion would land its animations at once.
console.log(`@@bench motion ${reduceMotion() ? "reduced" : "full"}`);

mount(Fixture);
