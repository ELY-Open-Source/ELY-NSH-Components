import { View } from "nsh";
import { FreightQuoteForm } from "ely/logistics";

/** 0715 FreightQuoteForm: asking for a freight price: origin and destination, the mode on a segment, the weight, and the quote shown big once it comes back. */
export function Demo() {
  return (
    <View class="gap-6">
      <FreightQuoteForm quote={0} currency="EUR" />
      <FreightQuoteForm quote={812.4} currency="EUR" variant="bare" />
    </View>
  );
}
