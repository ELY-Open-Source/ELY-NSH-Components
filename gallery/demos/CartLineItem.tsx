import { View } from "nsh";
import { CartLineItem } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0628 CartLineItem: one line of the cart: the product's thumbnail, name and options, the quantity stepped in place, the line amount kept in step and a remove key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CartLineItem name={sample.products[0]} detail={sample.line_details[0]} src={sample.photos[0]} price={49} quantity={1} currency="USD" />
      <CartLineItem name={sample.products[1]} detail={sample.line_details[1]} src={sample.photos[1]} price={320} quantity={2} currency="USD" variant="film" />
    </View>
  );
}
