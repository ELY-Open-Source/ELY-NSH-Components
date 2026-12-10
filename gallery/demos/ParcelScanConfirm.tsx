import { View } from "nsh";
import { ParcelScanConfirm } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0782 ParcelScanConfirm: confirming the parcel at the door: scanned by camera or typed after its prefix, the parcel named on a badge once it matches the stop, then confirmed. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParcelScanConfirm src={sample.camera} prefix="1Z" expected={sample.waybills} />
      <ParcelScanConfirm src={sample.camera} prefix="1Z" expected={sample.waybills} variant="photo" />
    </View>
  );
}
