.PHONY: aeroweift-flowfield-check aeroweift-flowfield-test aeroweift-flowfield-fixture

aeroweift-flowfield-check: aeroweift-flowfield-test aeroweift-flowfield-fixture

aeroweift-flowfield-test:
	python3 -m unittest discover -s tools/aeroweift-flowfield-reference -p 'test_*.py' -v

aeroweift-flowfield-fixture:
	python3 tools/aeroweift-flowfield-reference/flowfield_reference.py benchmarks/aero/vertiport-flowfield/fixtures/synthetic-single-rotor-criterion.json
