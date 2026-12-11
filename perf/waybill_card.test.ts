import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0704 WaybillCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0704" } });
  await measure(app, "0704 WaybillCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0704 WAYBILLCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
