.PHONY: aeroweift-flowfield-check aeroweift-flowfield-test aeroweift-flowfield-fixture aeroweift-flowfield-analytic

aeroweift-flowfield-check: aeroweift-flowfield-test aeroweift-flowfield-fixture aeroweift-flowfield-analytic

aeroweift-flowfield-test:
	python3 -m unittest discover -s tools/aeroweift-flowfield-reference -p 'test_*.py' -v

aeroweift-flowfield-fixture:
	python3 tools/aeroweift-flowfield-reference/flowfield_reference.py benchmarks/aero/vertiport-flowfield/fixtures/synthetic-single-rotor-criterion.json

aeroweift-flowfield-analytic:
	python3 tools/aeroweift-flowfield-reference/actuator_disk_reference.py 500 1.225 1.0
