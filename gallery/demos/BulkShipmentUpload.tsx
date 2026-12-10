import { View } from "nsh";
import { BulkShipmentUpload } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0721 BulkShipmentUpload: many shipments from one sheet: dropped, uploading, its problems listed with a jump to each row, its first rows previewed, then created in one go. */
export function Demo() {
  return (
    <View class="gap-6">
      <BulkShipmentUpload files={sample.sheets} progress={[1, 0.4]} states={[2, 1]} rows={sample.bulk_rows} errors={sample.bulk_errors} />
      <BulkShipmentUpload files={sample.sheets} progress={[1, 1]} states={[2, 2]} rows={sample.bulk_rows} errors={[]} variant="strip" />
    </View>
  );
}
