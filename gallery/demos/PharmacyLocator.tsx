import { View } from "nsh";
import { PharmacyLocator } from "ely/medical";
import { sample } from "../samples/medical";

/** 0908 PharmacyLocator: pharmacies nearby plotted by how far east and north they lie, narrowed by services such as open all night or vaccines, and each as a tile with its distance and hours. */
export function Demo() {
  return (
    <View class="gap-6">
      <PharmacyLocator pharmacies={sample.pharmacies} lines={sample.pharmacy_lines} places={sample.pharmacy_places} services={[[0, 1], [1], [0, 2], [2]]} />
      <PharmacyLocator pharmacies={sample.pharmacies} lines={sample.pharmacy_lines} places={sample.pharmacy_places} services={[[0, 1], [1], [0, 2], [2]]} variant="scatter" />
    </View>
  );
}
