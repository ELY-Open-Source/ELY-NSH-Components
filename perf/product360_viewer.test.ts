import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0605 Product360Viewer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0605" } });
  await measure(app, "0605 Product360Viewer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
