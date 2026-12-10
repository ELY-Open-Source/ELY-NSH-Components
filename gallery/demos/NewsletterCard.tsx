import { View } from "nsh";
import { NewsletterCard } from "ely/media";
import { sample } from "../samples/media";

/** 1975 NewsletterCard: a newsletter sign-up: its name, how often it comes and a line about it, an email field and the sign-up key, then a thank-you. */
export function Demo() {
  return (
    <View class="gap-6">
      <NewsletterCard name={sample.newsletter} cadence={sample.cadence} pitch={sample.pitch} />
      <NewsletterCard name={sample.newsletter} cadence={sample.cadence} pitch={sample.pitch} variant="bare" />
    </View>
  );
}
