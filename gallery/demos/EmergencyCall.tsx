import { View } from "nsh";
import { EmergencyCall } from "ely/home";

/** 1556 EmergencyCall: calling for help: the service to call with its number, the home's address to read out, and a key held to call. */
export function Demo() {
  return (
    <View class="gap-6">
      <EmergencyCall service={0} address="12 Maple Road, Leeds" />
      <EmergencyCall service={2} address="4 Lake Lane, Keswick" variant="card" />
    </View>
  );
}
