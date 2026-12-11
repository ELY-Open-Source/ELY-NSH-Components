import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1155 ChurnRiskList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1155" } });
  await measure(app, "1155 ChurnRiskList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1155 CHURNRISKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
