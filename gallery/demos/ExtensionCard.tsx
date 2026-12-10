import { View } from "nsh";
import { ExtensionCard } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1271 ExtensionCard: one editor extension on a card: its name, publisher and version, what it does, its rating and installs, and a key to install or remove it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExtensionCard name={sample.ext_name} publisher={sample.ext_publisher} version="2.4.1" description={sample.ext_description} rating={4} installs={1250000} />
      <ExtensionCard name={sample.ext_name} publisher={sample.ext_publisher} version="2.4.1" description={sample.ext_description} rating={5} installs={83000} done={true} variant="ink" />
    </View>
  );
}
