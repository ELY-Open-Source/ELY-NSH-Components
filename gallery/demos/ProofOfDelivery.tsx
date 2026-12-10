import { View } from "nsh";
import { ProofOfDelivery } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0710 ProofOfDelivery: the proof a parcel arrived: the doorstep photo, who signed and when and where, a code to check it by and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProofOfDelivery photo={sample.photos[0]} details={sample.pod_details} code={sample.pod_code} />
      <ProofOfDelivery photo={sample.photos[1]} details={sample.pod_details} code={sample.pod_code} variant="accent" />
    </View>
  );
}
