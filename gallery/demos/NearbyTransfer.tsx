import { View } from "nsh";
import { NearbyTransfer } from "ely/banking";
import { sample } from "../samples/banking";

/** 0507 NearbyTransfer: paying the phone held close: bars of how near it is, a lamp once paired, who it belongs to, a held key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <NearbyTransfer name={sample.request_name} strength={4} amount={25} currency="USD" />
      <NearbyTransfer name="" strength={1} amount={25} currency="USD" variant="ink" />
    </View>
  );
}
