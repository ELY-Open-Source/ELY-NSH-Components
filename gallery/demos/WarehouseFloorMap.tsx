import { View } from "nsh";
import { WarehouseFloorMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0722 WarehouseFloorMap: the warehouse floor as a heat grid of aisles by bays, each cell as full as its racks; a cell picked names its zone below. */
export function Demo() {
  return (
    <View class="gap-6">
      <WarehouseFloorMap aisles={sample.aisles} bays={sample.bays} fill={sample.floor_fill} />
      <WarehouseFloorMap aisles={sample.aisles} bays={sample.bays} fill={sample.floor_fill} variant="dots" />
    </View>
  );
}
