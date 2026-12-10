import { signal, View } from "nsh";
import { DestinationSheet } from "ely/travel";
import { Button } from "ely/ui";
import { sample } from "../samples/travel";

/** 1730 DestinationSheet: where to go: a sheet that rises with a search box and the recent places under it. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.destination_open} onPress={() => open.set(true)} /> <DestinationSheet open={open()} places={sample.recent_places} addresses={sample.recent_addresses} onPick={() => open.set(false)} onClose={() => open.set(false)} /></View>);
}
