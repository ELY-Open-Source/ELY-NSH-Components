import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1434 ColorLabels: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1434" } });
  await measure(app, "1434 ColorLabels theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
