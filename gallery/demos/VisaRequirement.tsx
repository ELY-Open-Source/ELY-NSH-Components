import { View } from "nsh";
import { VisaRequirement } from "ely/travel";
import { sample } from "../samples/travel";

/** 1835 VisaRequirement: whether a visa is needed: the answer on a banner coloured by it, how long one may stay, the cost and the wait, and a link to the official source. */
export function Demo() {
  return (
    <View class="gap-6">
      <VisaRequirement result={1} details={sample.visa_details} />
      <VisaRequirement result={2} details={sample.visa_details} variant="cells" />
    </View>
  );
}
