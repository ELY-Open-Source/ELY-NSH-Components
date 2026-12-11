import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0187 HoverCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0187" } });
  await measure(app, "0187 HoverCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0187 HOVERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
