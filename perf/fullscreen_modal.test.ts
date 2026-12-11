import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0189 FullscreenModal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0189" } });
  await measure(app, "0189 FullscreenModal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0189 FULLSCREENMODAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
