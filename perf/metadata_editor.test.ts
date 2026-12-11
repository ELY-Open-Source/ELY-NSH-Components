import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1383 MetadataEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1383" } });
  await measure(app, "1383 MetadataEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1383 METADATAEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
