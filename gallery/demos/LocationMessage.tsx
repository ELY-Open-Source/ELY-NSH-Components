import { View } from "nsh";
import { LocationMessage } from "ely/social";
import { sample } from "../samples/social";

/** 1851 LocationMessage: a place sent in a chat: a map tile under crop marks, the place's name and address, and keys to open directions or copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LocationMessage src={sample.map_tile} place={sample.place} address={sample.address} live="" />
      <LocationMessage src={sample.map_tile} place={sample.place} address={sample.address} live="1 h" variant="plain" />
    </View>
  );
}
