.PHONY: update-graphics

update-graphics:
	git submodule update --remote apps/lampadion-gui/assets/graphics

submodule-init:
	git submodule update --init --recursive
