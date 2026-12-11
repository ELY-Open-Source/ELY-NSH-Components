import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0074 Tag: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0074" } });
  await measure(app, "0074 Tag mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0074 TAG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
