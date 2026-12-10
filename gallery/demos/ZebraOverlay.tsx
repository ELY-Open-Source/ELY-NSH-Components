import { View } from "nsh";
import { ZebraOverlay } from "ely/video";

/** 1452 ZebraOverlay: zebra stripes over bright areas: a rocker to show them, the level they start at, and a lamp while any area is over. */
export function Demo() {
  return (
    <View class="gap-6">
      <ZebraOverlay checked level={95} lit />
      <ZebraOverlay level={70} variant="ink" />
    </View>
  );
}
