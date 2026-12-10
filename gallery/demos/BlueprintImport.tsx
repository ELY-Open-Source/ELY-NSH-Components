import { View } from "nsh";
import { BlueprintImport } from "ely/home";

/** 1595 BlueprintImport: bring in an automation blueprint: a link to paste, or a YAML or JSON file to drop. */
export function Demo() {
  return (
    <View class="gap-6">
      <BlueprintImport url="" />
      <BlueprintImport url="example.com/blueprint" invalid variant="strip" />
    </View>
  );
}
