import { View } from "nsh";
import { DeviceRename } from "ely/home";

/** 1607 DeviceRename: a device's name to edit in place, with a line on what makes a good name. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeviceRename value="Lamp 2" />
      <DeviceRename value="Reading lamp" variant="title" />
    </View>
  );
}
