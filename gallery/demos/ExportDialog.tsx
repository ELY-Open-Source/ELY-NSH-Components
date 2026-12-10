import { signal, View } from "nsh";
import { ExportDialog } from "ely/audio";
import { Button } from "ely/ui";
import { sample } from "../samples/audio";

/** 1380 ExportDialog: a dialog to bounce the song to a file: the file name, the format, the bit depth, and export and cancel keys. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.export_open} onPress={() => open.set(true)} />
      <ExportDialog open={open()} name="night-drive-master" formats={sample.export_formats} depths={sample.bit_depths} onExport={() => open.set(false)} onCancel={() => open.set(false)} />
    </View>
  );
}
