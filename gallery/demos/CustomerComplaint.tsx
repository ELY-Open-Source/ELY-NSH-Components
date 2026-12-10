import { View } from "nsh";
import { CustomerComplaint } from "ely/industry";
import { sample } from "../samples/industry";

/** 2260 CustomerComplaint: a customer complaint: who raised it about which product, what they reported, where its handling stands, and a key to respond. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerComplaint customer="Nordtek AB" product="Pump PX-40" text={sample.complaint} stage={1} />
      <CustomerComplaint customer="Hallmark Foods" product="Valve V-8" text={sample.complaint} stage={3} variant="rail" />
    </View>
  );
}
