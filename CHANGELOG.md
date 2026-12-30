# Changelog

## 0.1.1

### Fixed

- A partly filled order kept its full size, so it could fill for more than was placed and drive volumes negative. Partial fills now reduce the resting order.

Nothing else changes from 0.1.0. See 0.2.0 for further fixes, some of which are breaking.

## 0.1.0

- First version.
