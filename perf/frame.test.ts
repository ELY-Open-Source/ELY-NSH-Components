import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0110 Frame: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0110" } });
  await measure(app, "0110 Frame mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0110 FRAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
