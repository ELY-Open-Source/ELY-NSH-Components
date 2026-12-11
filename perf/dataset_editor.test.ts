import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2597 DatasetEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2597" } });
  await measure(app, "2597 DatasetEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2597 DATASETEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
