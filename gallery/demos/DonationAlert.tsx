import { View } from "nsh";
import { DonationAlert } from "ely/video";

/** 1495 DonationAlert: a tip coming in as a notice on stream, the least tip that raises one, and a chip to read the message aloud. */
export function Demo() {
  return (
    <View class="gap-6">
      <DonationAlert open donor="mira tipped $10" message="Loved the harbour segment!" minimum={5} />
      <DonationAlert open donor="kai tipped $3" message="Hi from Bergen" minimum={2} variant="snack" />
    </View>
  );
}
