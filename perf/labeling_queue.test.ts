import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2598 LabelingQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2598" } });
  await measure(app, "2598 LabelingQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2598 LABELINGQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
