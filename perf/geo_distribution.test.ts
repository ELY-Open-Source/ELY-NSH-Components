import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1081 GeoDistribution: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1081" } });
  await measure(app, "1081 GeoDistribution mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1081 GEODISTRIBUTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
