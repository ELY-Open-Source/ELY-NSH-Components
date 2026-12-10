import { View } from "nsh";
import { TicketPurchase } from "ely/travel";
import { sample } from "../samples/travel";

/** 1757 TicketPurchase: buying tickets: the kinds with their prices, how many, and a pay key that spins while it pays. */
export function Demo() {
  return (
    <View class="gap-6">
      <TicketPurchase tickets={sample.ticket_kinds} rules={sample.ticket_rules} prices={sample.ticket_prices} />
      <TicketPurchase tickets={sample.ticket_kinds} rules={sample.ticket_rules} prices={sample.ticket_prices} variant="list" />
    </View>
  );
}
