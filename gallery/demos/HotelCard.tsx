import { View } from "nsh";
import { HotelCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1794 HotelCard: one hotel: its photos to swipe, the name, area and price a night, its stars, and a key to see the rooms. */
export function Demo() {
  return (
    <View class="gap-6">
      <HotelCard images={sample.hotel_images} name={sample.hotel_name} area={sample.hotel_area} price={sample.hotel_price} stars={4} />
      <HotelCard images={sample.hotel_images} name={sample.hotel_name} area={sample.hotel_area} price={sample.hotel_price} stars={3} variant="peek" />
    </View>
  );
}
