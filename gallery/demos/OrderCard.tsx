import { View } from "nsh";
import { OrderCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0647 OrderCard: one order as a card: number, date and total, its products as a row of thumbnails, the status on a badge and a split key for track, return or buy again. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderCard order={sample.order_number} date={sample.order_date} total={sample.prices[1]} status={sample.order_status} photos={sample.photos} />
      <OrderCard order={sample.order_number} date={sample.order_date} total={sample.prices[1]} status={sample.order_status} photos={sample.photos} variant="rail" />
    </View>
  );
}
