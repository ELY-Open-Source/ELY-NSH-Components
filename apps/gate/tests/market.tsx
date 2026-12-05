import { mount, View } from "nsh";
import { Market } from "../market";

function Fixture() {
  return (
    <View class="flex-1 p-6">
      <Market />
    </View>
  );
}

mount(Fixture);
