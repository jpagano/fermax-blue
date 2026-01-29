export interface Pairing {
  id: string;
  deviceId: string;
  tag: string;
  status: string;
  appBuild?: number;
  appVersion?: string;
  phoneModel?: string;
  phoneOS?: string;
  address?: string;
  accessDoorMap?: Record<string, AccessDoor>;
}

export interface AccessDoor {
  title: string;
  accessId: {
    block: number;
    subblock: number;
    number: number;
  };
  visible: boolean;
}

export interface Credentials {
  username: string;
  password: string;
}
