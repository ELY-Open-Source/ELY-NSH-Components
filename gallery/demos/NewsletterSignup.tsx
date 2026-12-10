import { View } from "nsh";
import { NewsletterSignup } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0677 NewsletterSignup: joining the mailing list: an email box, a consent tick, a subscribe key that works while it sends, then a thanks in its place. */
export function Demo() {
  return (
    <View class="gap-6">
      <NewsletterSignup />
      <NewsletterSignup error={sample.email_error} variant="ink" />
    </View>
  );
}
