import { mount, signal, Storage, Text, View } from "nsh";
import { AttachmentBar, Dropzone, FileBrowser, FileCard, FileList, FilePreview, FileUpload, ImageUploader, PdfViewer, UploadProgress } from "ely-nsh";

// Test-only probes: each file control writes what it reports as `<name>=<value>`; storage `only` picks the case.
const only = await Storage.getItem("only");
const file = (name: string, size: number | null, progress: number | null = null, error = "") => ({ name, size, progress, error });

function Fixture() {
  const got = signal("none");
  const list = signal([file("kick.wav", 2048), file("snare.wav", 4096, 0.5), file("bass.wav", 1024, 0.2, "Too large")]);
  const path = signal(["Root"]);
  const entries = [{ name: "Stems", folder: true, size: null }, { name: "kick.wav", folder: false, size: 2048 }];
  const many = Array.from({ length: 100 }, (_, i) => file(`Take ${i + 1}.wav`, 1024));
  const folders = Array.from({ length: 100 }, (_, i) => ({ name: `Take ${i + 1}.wav`, folder: false, size: 1024 }));
  const say = (what: string) => ({ value }: { value: unknown }) => got.set(`${what}:${value}`);
  return (
    <View class="w-[480px] h-[700px] gap-2 p-6">
      {only === "FileUpload" && <FileUpload label="Probe" accept={["wav"]} multiple onPick={say("pick")} />}
      {only === "Dropzone" && <Dropzone label="Probe" accept={["wav"]} multiple onPick={say("pick")} />}
      {only === "ImageUploader" && <ImageUploader label="Probe" accept={["png"]} onPick={say("pick")} />}
      {only === "FileCard" && <FileCard file={list()[2]} onRemove={() => got.set("remove")} onRetry={() => got.set("retry")} onPress={() => got.set("press")} />}
      {only === "FileList" && <FileList label="Probe" files={list()} onRemove={({ value }) => { got.set(`remove:${value}`); list.set(list().filter((_, i) => i !== value)); }} />}
      {only === "UploadProgress" && <UploadProgress label="Probe" files={list()} onRetry={({ value }) => { got.set(`retry:${value}`); list.set(list().map((f) => ({ ...f, progress: 1, error: "" }))); }} />}
      {only === "FileCardOff" && <FileCard file={list()[0]} disabled onPress={() => got.set("press")} />}
      {only === "FileList100" && <FileList label="Probe" files={many} onPress={say("press")} onRemove={say("remove")} />}
      {only === "FileBrowser100" && <FileBrowser label="Probe" path={path()} entries={folders} selected={1} onOpen={say("open")} />}
      {only === "AttachmentBar" && <AttachmentBar label="Probe" files={list()} onRemove={say("remove")} />}
      {only === "FileBrowser" && <FileBrowser label="Probe" path={path()} entries={entries} onOpen={say("open")}
        onNavigate={({ value }) => { got.set(`up:${value}`); path.set(path().slice(0, value + 1)); }} />}
      {only === "FilePreview" && <FilePreview name="notes.txt" text="first line" />}
      {only === "FilePreviewOther" && <FilePreview name="session.als" src="file:///nowhere/session.als" />}
      {only === "PdfViewer" && <PdfViewer name="Probe sheet" src="https://example.com/sheet.pdf" />}
      {only === "PdfLocal" && <PdfViewer name="Probe sheet" src="file:///storage/emulated/0/Download/offline-sheet.pdf" />}
      {only === "FileUploadOff" && <Dropzone label="Probe" disabled onPick={say("pick")} />}
      <Text>{`got=${got()}`}</Text>
    </View>
  );
}

mount(Fixture);
