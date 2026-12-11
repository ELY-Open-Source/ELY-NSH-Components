import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0742 SkuDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0742" } });
  await measure(app, "0742 SkuDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0742 SKUDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
