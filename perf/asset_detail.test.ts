import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2205 AssetDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2205" } });
  await measure(app, "2205 AssetDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2205 ASSETDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
