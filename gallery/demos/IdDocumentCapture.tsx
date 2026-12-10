import { View } from "nsh";
import { IdDocumentCapture } from "ely/banking";

/** 0571 IdDocumentCapture: photographing an ID: the kind picked, the front then the back framed for scanning, both shown side by side once taken. */
export function Demo() {
  return (
    <View class="gap-6">
      <IdDocumentCapture src="" front="" back="" />
      <IdDocumentCapture src="" front="" back="" variant="photo" />
    </View>
  );
}
