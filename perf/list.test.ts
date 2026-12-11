import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0146 List: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0146" } });
  await measure(app, "0146 List mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0146 LIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
