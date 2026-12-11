import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0886 PathologySlideViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0886" } });
  await measure(app, "0886 PathologySlideViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0886 PATHOLOGYSLIDEVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
