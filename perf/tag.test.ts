import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0074 Tag: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0074" } });
  await measure(app, "0074 Tag theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
