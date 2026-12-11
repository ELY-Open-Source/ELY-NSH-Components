import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1397 KeyframeLane: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1397" } });
  await measure(app, "1397 KeyframeLane mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1397 KEYFRAMELANE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
