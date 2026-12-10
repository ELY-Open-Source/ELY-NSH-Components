import { View } from "nsh";
import { IntegrationBridge } from "ely/home";
import { sample } from "../samples/home";

/** 1613 IntegrationBridge: linking the home to another platform: the platform, its settings as key and value pairs, and a key to connect. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntegrationBridge service={0} pairs={sample.bridge_pairs} />
      <IntegrationBridge service={2} pairs={sample.bridge_pairs} variant="ink" />
    </View>
  );
}
