import { View } from "nsh";
import { ReferralCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0849 ReferralCard: a referral to a specialist: the specialty and clinic, why, until when it is valid, how far it has got from referred to seen, and a key to book. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReferralCard specialty={sample.specialties[1]} clinic={sample.clinics[1]} reason={sample.referral_reason} expires="2027-03-01" />
      <ReferralCard specialty={sample.specialties[0]} clinic={sample.clinics[0]} reason={sample.referral_reason} expires="2027-03-01" stage={1} variant="numbered" />
    </View>
  );
}
