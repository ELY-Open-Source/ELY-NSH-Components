import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0250 FileBrowser: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0250" } });
  await measure(app, "0250 FileBrowser theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
