import { View } from "nsh";
import { WifiProvision } from "ely/home";
import { sample } from "../samples/home";

/** 1599 WifiProvision: giving a new device the Wi‑Fi: the network with its signal, the password, and a key to connect, busy while it joins. */
export function Demo() {
  return (
    <View class="gap-6">
      <WifiProvision networks={sample.networks} bars={3} />
      <WifiProvision networks={sample.networks} bars={1} running variant="ink" />
    </View>
  );
}
