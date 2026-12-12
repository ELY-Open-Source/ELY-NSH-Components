import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0742 SkuDetail: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0742" } });
  await measure(app, "0742 SkuDetail theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
