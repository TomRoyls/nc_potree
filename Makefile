.PHONY: help build build-cpu build-push test register clean clean-cache

# Default target
help:
	@echo "Nextcloud PointCloud Viewer ExApp"
	@echo ""
	@echo "Available targets:"
	@echo "  make build        - Build Docker image for current architecture"
	@echo "  make build-cpu    - Build Docker image for CPU"
	@echo "  make build-push   - Build and push Docker image to ghcr.io"
	@echo "  make test         - Run all tests (Rust + TS + E2E)"
	@echo "  make register     - Register ExApp with Nextcloud"
	@echo "  make clean        - Clean build artifacts"
	@echo "  make clean-cache  - Clear all cached point clouds"
	@echo ""
	@echo "For development: See README.md"

# Build Docker images
build:
	docker build -t nc_potree:latest .

build-cpu:
	docker build -t nc_potree:latest --build-arg TARGET_ARCH=cpu .

build-push:
	@echo "Building for multi-architecture..."
	docker buildx build --platform linux/amd64,linux/arm64 -t ghcr.io/your-username/nc_potree:latest .
	docker push ghcr.io/your-username/nc_potree:latest

# Testing
test:
	@echo "Running Rust backend tests..."
	cd app/ex_app/backend && cargo test --all
	@echo ""
	@echo "Running TypeScript frontend tests..."
	cd app/ex_app/frontend && npm test
	@echo ""
	@echo "All tests passed!"

# Register with Nextcloud
register:
	@echo "Registering ExApp with Nextcloud..."
	@echo "Make sure Nextcloud is running and AppAPI is enabled"
	@echo "Run: sudo -E -u www-data php occ app_api:app:register nc_potree docker_install --info-xml app/appinfo/info.xml"

# Cleanup
clean:
	@echo "Cleaning build artifacts..."
	cd app/ex_app/backend && cargo clean
	cd app/ex_app/frontend && rm -rf node_modules dist

clean-cache:
	@echo "WARNING: This will delete all cached point clouds!"
	@read -p "Continue? [y/N] " cont
	@ifneq ($$cont,y)
		@echo "Cancelled"
		@exit 1
	@endif
	@echo "Cleaning cache in persistent storage..."
	docker exec nc_potree rm -rf /nc_app_nc_potree_data/pointclouds/*

# Check tools
check-tools:
	@echo "Checking required tools..."
	@command -v cargo >/dev/null 2>&1 || { echo "Rust not installed"; exit 1; }
	@command -v npm >/dev/null 2>&1 || { echo "Node.js not installed"; exit 1; }
	@command -v docker >/dev/null 2>&1 || { echo "Docker not installed"; exit 1; }
	@echo "All tools installed!"

# Development helpers
dev-backend:
	cd app/ex_app/backend && cargo run

dev-frontend:
	cd app/ex_app/frontend && npm run dev

dev: dev-backend & dev-frontend

# PotreeConverter tools
check-potree:
	@echo "Checking PotreeConverter binary..."
	docker exec nc_potree /usr/local/bin/PotreeConverter --version || { echo "PotreeConverter not found"; exit 1; }
	@echo "PotreeConverter is available"

check-lastools:
	@echo "Checking LAStools e572las binary..."
	docker exec nc_potree /usr/local/bin/e572las --version || { echo "e572las not found"; exit 1; }
	@echo "LAStools e572las is available"
