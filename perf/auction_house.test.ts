import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2162 AuctionHouse: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2162" } });
  await measure(app, "2162 AuctionHouse mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2162 AUCTIONHOUSE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
