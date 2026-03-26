# 🚀 BitTorrent Lite

A lightweight, decentralized Peer-to-Peer (P2P) file-sharing application built with Rust and `libp2p`.

---

## 📋 Prerequisites

- Both computers must be connected to the **same local network (Wi-Fi or LAN)**.
- If you are running the `.exe` on Windows, you **must** allow the application through the Windows Defender Firewall when prompted for both Private and Public networks.

---

## 🛠️ Step 1: Setup

1. Build the release executable:

   ```bash
   cargo build --release
   ```

2. Locate the executable:

   ```
   target/release/bittorrent-lite.exe
   ```

3. Copy the `bittorrent-lite.exe` file to both computers (PC 1 and PC 2).

4. Run the application once on both systems to generate the `shared` directory:

   ```bash
   .\bittorrent-lite.exe
   ```

5. Press `Ctrl + C` to stop the application.

6. On **PC 1 (Sender)**, place a test file (e.g., `hello.txt` or `image.jpg`) inside the newly created `shared` folder.

---

## 🖥️ Step 2: Start PC 1 (Sender)

1. Open a terminal (PowerShell or Command Prompt) in the folder containing the `.exe`.

2. Start the node:

   ```bash
   .\bittorrent-lite.exe
   ```

3. The terminal will display:

   ```
   ✅ Peer ID: [LONG_STRING]
   ```

4. **Keep this window open** and copy the Peer ID.

---

## 💻 Step 3: Start PC 2 (Receiver)

1. Open a terminal in the folder containing the `.exe`.

2. Start the node on a different port:

   ```bash
   .\bittorrent-lite.exe --port 8000
   ```

3. Wait **5–15 seconds** for peer discovery.

4. You should see:

   ```
   🔍 Discovered peer: [PC_1_PEER_ID]
   ```

---

## 📥 Step 4: Transfer the File

### 1. (Optional) List available files

```plaintext
ask [PC_1_PEER_ID]
```

### 2. Download a file

```plaintext
download [PC_1_PEER_ID] hello.txt
```

> Replace `hello.txt` with your actual filename.

---

## 🎉 Success!

- You will see:

  ```
  💾 Received file data...
  ```

- The file will be saved in PC 2’s `shared` folder as:

  ```
  downloaded_hello.txt
  ```

---

## 🧠 Notes

- Ensure both PCs remain on the same network during the transfer.
- Firewall permissions are critical for successful peer discovery.
- Ports must not conflict between peers.

---

## 📦 Tech Stack

- **Rust**
- **libp2p**

---

## ✨ Features

- Peer-to-peer file transfer
- Automatic peer discovery
- Simple CLI-based commands
- Lightweight and fast

---