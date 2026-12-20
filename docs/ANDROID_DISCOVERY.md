# Android printer discovery

## Current implementation

The Devices screen can open the Android system service picker for the DNS-SD service type _printer._tcp. The app receives the selected service name, advertised host address, service type and port, then displays them for the current session.

The _printer._tcp string was present in the macOS vendor installer package. That is evidence that the installer knows this service type; it is not proof that every M7206W firmware advertises it.

## Local-network permission

The app targets API 37 and does not declare ACCESS_LOCAL_NETWORK. On devices that provide T Extensions 22 or Android 17/API 37, the code uses DiscoveryRequest.FLAG_SHOW_PICKER. The user selects a service in system UI, and Android grants access to that selected service instead of exposing general local-network discovery.

Older devices fall back to manual address entry. The app does not run broad mDNS scans.

## What selection means

A selected service provides discovery metadata only. It does not confirm that the printer is reachable for a print job and does not identify a supported print protocol by itself.

The port and service type are displayed as advertised values. The app does not assume that the service is IPP, LPR, or raw PDL, and it does not send data to the selected endpoint.

The selected address is kept in memory only. It is not written to preferences because local addresses can change. A later connection attempt should refresh service information from NSD before using the address.

## Validation still required

1. Confirm that the target M7206W advertises _printer._tcp on the firmware in use.
2. Compare the advertised service name, address, port and TXT attributes with the macOS vendor utility.
3. Identify the transport used by the Linux filter and macOS driver before implementing a socket client.
4. Add explicit connection validation and a cancellable job state machine before enabling the Print button.
