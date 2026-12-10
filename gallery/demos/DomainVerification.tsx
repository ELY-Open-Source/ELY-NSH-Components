import { View } from "nsh";
import { DomainVerification } from "ely/saas";
import { sample } from "../samples/saas";

/** 1094 DomainVerification: proving a company owns its email domain: the domain, the TXT record to add at its DNS host with a copy key, the check's state, and a key to check now. */
export function Demo() {
  return (
    <View class="gap-6">
      <DomainVerification domain={sample.domain_name} record={sample.txt_record} state={0} />
      <DomainVerification domain={sample.domain_name} record={sample.txt_record} state={2} variant="bare" />
    </View>
  );
}
