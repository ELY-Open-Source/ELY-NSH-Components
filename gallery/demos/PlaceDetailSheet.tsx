import { signal, View } from "nsh";
import { PlaceDetailSheet } from "ely/travel";
import { Button } from "ely/ui";
import { sample } from "../samples/travel";

/** 1811 PlaceDetailSheet: a place in full: a sheet that rises with the name, keys to go, call, save or share, and tabs for the overview, reviews and details. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.place_open} onPress={() => open.set(true)} /> <PlaceDetailSheet open={open()} name={sample.place_name} sections={sample.place_sections} onClose={() => open.set(false)} /></View>);
}
