import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1847 ImageMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1847" } });
  await measure(app, "1847 ImageMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1847 IMAGEMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
