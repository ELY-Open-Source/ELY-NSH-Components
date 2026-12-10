import { View } from "nsh";
import { OnboardingWelcome } from "ely/banking";
import { sample } from "../samples/banking";

/** 0570 OnboardingWelcome: the first screens of a new account: the bank's lockup over pages that say what it offers, skipped or started. */
export function Demo() {
  return (
    <View class="gap-6">
      <OnboardingWelcome bank={sample.bank} />
      <OnboardingWelcome bank={sample.bank} variant="ink" />
    </View>
  );
}
