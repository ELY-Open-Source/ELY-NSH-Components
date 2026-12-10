import { View } from "nsh";
import { LensSelector } from "ely/video";
import { sample } from "../samples/video";

/** 1458 LensSelector: the lens in use: keys for each lens, its focal length, and the zoom to drag between them. */
export function Demo() {
  return (
    <View class="gap-6">
      <LensSelector lenses={sample.lenses} focal={26} />
      <LensSelector lenses={sample.lenses} focal={77} variant="outline" />
    </View>
  );
}
