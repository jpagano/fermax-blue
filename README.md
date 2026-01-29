# Fermax Blue

A cross-platform desktop application for controlling Fermax door access systems. Built with Tauri, React, and TypeScript, Fermax Blue provides a secure and user-friendly interface for managing door access through the Fermax Blue API.

## Features

- **Secure Authentication**: OAuth-based authentication with Fermax Blue API
- **Credential Management**: Secure storage of credentials using system keyring
- **Door Control**: Open doors remotely through paired devices
- **Device Management**: Support for multiple device pairings
- **F1 Calling**: Call F1 (intercom) functionality
- **Auto-Login**: Automatic login with saved credentials
- **Modern UI**: Clean, responsive interface built with TailwindCSS and shadcn/ui

## Tech Stack

### Frontend

- **React 19** - UI framework
- **TypeScript** - Type safety
- **Vite** - Build tool and dev server
- **TailwindCSS** - Styling
- **shadcn/ui** - UI component library
- **Lucide React** - Icons

### Backend

- **Rust** - Core application logic
- **Tauri 2** - Desktop app framework
- **reqwest** - HTTP client for API calls
- **tokio** - Async runtime
- **serde** - Serialization/deserialization
- **tauri-plugin-keyring** - Secure credential storage

### Development Tools

- **Bun** - Package manager and runtime
- **TypeScript** - Type checking

## Prerequisites

Before you begin, ensure you have the following installed:

- **Bun** (v1.0 or later) - [Install Bun](https://bun.sh/)
- **Rust** (latest stable) - [Install Rust](https://www.rust-lang.org/tools/install)
- **Node.js** (v18 or later) - Required for Tauri build tools
- **System Dependencies**:
  - **macOS**: Xcode Command Line Tools
  - **Linux**: `libwebkit2gtk-4.0-dev`, `build-essential`, `curl`, `wget`, `libssl-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`
  - **Windows**: Microsoft Visual Studio C++ Build Tools

## Installation

1. **Clone the repository**:

   ```bash
   git clone <repository-url>
   cd fermax-blue
   ```

2. **Install frontend dependencies**:

   ```bash
   bun install
   ```

3. **Install Rust dependencies** (automatically handled by Cargo):
   ```bash
   cd src-tauri
   cargo build
   cd ..
   ```

## Development

### Running the Development Server

Start the development server with hot-reload:

```bash
bun run dev
```

This will:

- Start the Vite dev server on `http://localhost:1420`
- Launch the Tauri application window
- Enable hot-reload for both frontend and backend changes

### Building for Production

Build the application for your current platform:

```bash
bun run tauri build
```

This will:

- Compile the TypeScript frontend
- Build the Rust backend
- Create a distributable package in `src-tauri/target/release/bundle/`

### Available Scripts

- `bun run dev` - Start development server
- `bun run build` - Build frontend only
- `bun run preview` - Preview production build
- `bun run tauri dev` - Run Tauri in development mode
- `bun run tauri build` - Build Tauri application

## Project Structure

```
fermax-blue/
├── src/                          # Frontend React application
│   ├── App.tsx                   # Main application component
│   ├── components/               # React components
│   │   └── ui/                   # shadcn/ui components
│   └── lib/                      # Utility functions
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs               # Application entry point
│   │   ├── lib.rs                # Tauri setup and command handlers
│   │   ├── blue_client.rs        # Fermax Blue API client
│   │   ├── state.rs              # Application state management
│   │   ├── setup.rs              # Application setup logic
│   │   └── commands/             # Tauri command handlers
│   │       ├── auth.rs           # Authentication commands
│   │       ├── credentials.rs    # Credential management
│   │       └── doors.rs          # Door control commands
│   ├── Cargo.toml                # Rust dependencies
│   └── tauri.conf.json           # Tauri configuration
├── package.json                  # Node.js dependencies and scripts
└── README.md                     # This file
```

## Usage

### First Time Setup

1. Launch the application
2. Enter your Fermax Blue username and password
3. Click "Login" to authenticate
4. Your credentials will be securely saved to the system keyring

### Using the Application

- **Login**: Enter your credentials and click "Login". Credentials are automatically saved for future sessions.
- **Select Device**: If you have multiple paired devices, select one from the dropdown menu.
- **Open Doors**: Click on any door button to open that door remotely.
- **Call F1**: Use the "Call F1" button to call the intercom.
- **Logout**: Click "Logout" to sign out and clear saved credentials.

## API Integration

The application integrates with the Fermax Blue API:

- **Authentication Endpoint**: `https://oauth-pro-duoxme.fermax.io/oauth/token`
- **Base API URL**: `https://pro-duoxme.fermax.io`

The application uses OAuth 2.0 for authentication and automatically handles token refresh.

## Security

- **Credential Storage**: Credentials are stored securely using the system keyring via `tauri-plugin-keyring`
- **Token Management**: Access tokens are managed securely and automatically refreshed when needed
- **No Hardcoded Secrets**: All authentication is handled through secure API calls

## Troubleshooting

### Build Issues

**Rust compilation errors**:

- Ensure you have the latest stable Rust toolchain: `rustup update stable`
- Clean and rebuild: `cd src-tauri && cargo clean && cargo build`

**Frontend build errors**:

- Clear node_modules and reinstall: `rm -rf node_modules bun.lock && bun install`

**Tauri build errors**:

- Ensure all system dependencies are installed (see Prerequisites)
- Check Tauri documentation for platform-specific requirements

### Runtime Issues

**Authentication fails**:

- Verify your Fermax Blue credentials are correct
- Check your internet connection
- Ensure the Fermax Blue API is accessible

**Doors not opening**:

- Verify you have proper access permissions for the selected device
- Check that the device is online and paired correctly
- Review error messages in the application

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## Development Guidelines

- Follow Rust best practices and use `cargo clippy` for linting
- Use TypeScript strict mode and ensure type safety
- Follow React best practices and component patterns
- Write clear commit messages
- Test your changes thoroughly before submitting

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Built with [Tauri](https://tauri.app/)
- UI components from [shadcn/ui](https://ui.shadcn.com/)
- Icons from [Lucide](https://lucide.dev/)

## Support

For issues, questions, or feature requests, please open an issue on the repository.
